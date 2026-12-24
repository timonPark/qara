use std::io;
use std::process::{ExitStatus, Stdio};
use std::time::Duration;

use futures_util::stream::{self, Stream};
use rustix::process::setsid;
use tempfile::TempDir;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, Command};
use tokio::sync::mpsc::{Receiver, Sender, channel};
use tokio::time::timeout;

use super::process_group::ProcessGroup;
use super::task::{Cleanup, Task};

/// 받는 쪽이 읽기를 기다리는 출력의 수.
const WAITING_OUTPUTS: usize = 64;

/// 끝내라고 한 CLI 가 스스로 끝나기를 기다리는 시간.
const TIME_TO_STOP: Duration = Duration::from_secs(5);

/// 실행한 CLI 에서 온 것 하나.
pub enum CliOutput {
    /// 표준 출력의 한 줄.
    Line(String),
    /// 표준 오류의 한 줄. 계정의 정보가 있을 수 있어 로그에 남기지 않는다.
    ErrorLine(String),
    /// 끝났다. 언제나 마지막에 온다.
    Exited(ExitStatus),
}

/// 실행 중인 CLI 하나.
struct Execution {
    child: Child,
    group: ProcessGroup,
    /// CLI 가 도는 폴더. 버리면 지워진다.
    folder: TempDir,
    outputs: Sender<CliOutput>,
    cleanup: Option<Cleanup>,
    /// 표준 출력에서 찾은, 치울 것의 이름.
    leftover: Option<String>,
}

/// 이 폴더에서 실행하고, 표준 입력으로 글을 넘기고, 나오는 것을 오는 대로 흘려보낸다.
pub fn execute(
    command: &mut Command,
    folder: TempDir,
    task: Task,
) -> io::Result<impl Stream<Item = CliOutput> + use<>> {
    let child = with_pipes(command.current_dir(folder.path())).spawn()?;
    let (outputs, received) = channel(WAITING_OUTPUTS);
    let execution = Execution {
        group: ProcessGroup::led_by(&child),
        child,
        folder,
        outputs,
        cleanup: task.cleanup,
        leftover: None,
    };
    tokio::spawn(execution.run(task.input));
    Ok(stream_of(received))
}

/// 새 세션에서, 입력과 출력을 서버와 주고받게 한다.
fn with_pipes(command: &mut Command) -> &mut Command {
    let command = command.stdin(Stdio::piped()).stdout(Stdio::piped());
    in_new_session(command.stderr(Stdio::piped()))
}

/// 새 세션에서 돌게 한다. 자식 프로세스까지 한 묶음이 되어 한 번에 끝낼 수 있고,
/// CLI 가 서버를 켠 터미널에 로그인을 묻느라 멈추지 않는다.
fn in_new_session(command: &mut Command) -> &mut Command {
    let start_session = || setsid().map(|_| ()).map_err(io::Error::from);
    // SAFETY: fork 와 exec 사이에서 돌므로 메모리를 할당하거나 잠그면 안 된다. setsid 는 시스템 호출 하나뿐이다.
    unsafe { command.pre_exec(start_session) }
}

/// 채널에 오는 것들.
fn stream_of(received: Receiver<CliOutput>) -> impl Stream<Item = CliOutput> {
    stream::unfold(received, async |mut received| {
        Some((received.recv().await?, received))
    })
}

impl Execution {
    /// 끝까지 읽거나 받는 쪽이 그만 받을 때까지 돌리고, 모두 정리한 뒤 끝났다고 알린다.
    async fn run(mut self, input: String) {
        let stop_reading = self.outputs.clone();
        let exited = tokio::select! {
            exited = self.relay_to_end(input) => exited,
            () = stop_reading.closed() => self.stop().await,
        };
        drop(self.folder);
        if let Some(cleanup) = self.cleanup {
            (cleanup.run)(self.leftover).await;
        }
        if let Ok(status) = exited {
            let _ = self.outputs.send(CliOutput::Exited(status)).await;
        }
    }

    /// 글을 넘기면서, 나오는 것을 끝날 때까지 전한다. 하나를 다 하고 다른 것을 하면 서로 기다리다 멈출 수 있다.
    async fn relay_to_end(&mut self, input: String) -> io::Result<ExitStatus> {
        let child = &mut self.child;
        let (stdin, stdout, stderr) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take());
        let leftover = &mut self.leftover;
        let find = self.cleanup.as_ref().map(|cleanup| cleanup.find);
        let line = |line: String| {
            *leftover = leftover.take().or_else(|| find?(&line));
            CliOutput::Line(line)
        };
        let (exited, ..) = tokio::join!(
            wait_for_all(child, &mut self.group),
            feed(stdin, input),
            relay_lines(stdout, &self.outputs, line),
            relay_lines(stderr, &self.outputs, CliOutput::ErrorLine),
        );
        exited
    }

    /// 스스로 정리하고 끝낼 시간을 준 뒤, 그래도 남아 있으면 강제로 끝낸다.
    async fn stop(&mut self) -> io::Result<ExitStatus> {
        self.group.ask_to_stop();
        let waiting = wait_for_all(&mut self.child, &mut self.group);
        if let Ok(exited) = timeout(TIME_TO_STOP, waiting).await {
            return exited;
        }
        self.group.end();
        self.child.wait().await
    }
}

/// CLI 가 끝나기를 기다리고, 남긴 자식 프로세스도 끝낸다. 자식이 출력을 쥐고 있으면 출력이 끝나지 않는다.
async fn wait_for_all(child: &mut Child, group: &mut ProcessGroup) -> io::Result<ExitStatus> {
    let exited = child.wait().await;
    group.end();
    exited
}

/// 한 줄씩 읽어 전한다.
async fn relay_lines(
    source: Option<impl AsyncRead + Unpin>,
    outputs: &Sender<CliOutput>,
    mut output: impl FnMut(String) -> CliOutput,
) {
    let Some(source) = source else { return };
    let mut lines = BufReader::new(source).split(b'\n');
    while let Ok(Some(line)) = lines.next_segment().await {
        let line = String::from_utf8_lossy(&line).into_owned();
        if outputs.send(output(line)).await.is_err() {
            return;
        }
    }
}

/// 글을 모두 넘기고 표준 입력을 닫는다. CLI 가 읽지 않고 끝나면 넘기지 못하는데, 그 까닭은 CLI 의 출력이 알린다.
async fn feed(stdin: Option<ChildStdin>, input: String) {
    if let Some(mut stdin) = stdin {
        let _ = stdin.write_all(input.as_bytes()).await;
    }
}
