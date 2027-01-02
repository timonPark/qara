//! 화면을 벗어나도 서버에서 끝까지 하는 일. 한 단계에서 한 번에 하나만 한다.
//! 저장하지 않으므로 서버를 끄면 하던 일도, 마지막 실패도 함께 사라진다.
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};

use futures_util::stream::{self, Stream};
use tokio::sync::Notify;
use tokio::sync::watch::{self, Receiver, Sender};

use crate::notices::{Notice, Progress, Watching};

/// 단계마다 마지막으로 시작한 일. 단계의 번호로 찾는다. 복사본은 같은 것을 함께 쓴다.
#[derive(Clone, Default)]
pub struct OngoingTasks(Arc<Mutex<HashMap<i64, Task>>>);

/// 시작한 일 하나. 끝난 뒤에도 다음 일을 시작할 때까지 남아, 떠났다 돌아온 화면이 마지막 실패를 본다.
#[derive(Clone)]
struct Task {
    basis: &'static str,
    /// 마지막 알림. 보는 창이 몇이든 모두 이것을 본다.
    latest: Receiver<Notice>,
    stop: Arc<Notify>,
}

/// 한 단계에서 일할 차례. 끝내거나 버리면 그 단계에서 다시 시작할 수 있다.
pub struct TaskTurn {
    latest: Sender<Notice>,
    /// 사람이 멈추라고 하면 울린다.
    stop: Arc<Notify>,
    /// 차례를 잡은 곳과 단계의 번호.
    place: (OngoingTasks, i64),
    /// 이 단계에서 앞서 한 일.
    before: Option<Task>,
}

impl OngoingTasks {
    /// 이 단계에서 일을 시작한다. 이미 하는 중이면 `None` 이다.
    pub fn start(&self, stage_id: i64, basis: &'static str, first: Progress) -> Option<TaskTurn> {
        self.change(|tasks| {
            let before = tasks.get(&stage_id).cloned();
            if before.as_ref().is_some_and(Task::is_running) {
                return None;
            }
            let (latest, watched) = watch::channel(Notice::Progress(first));
            let task = Task::new(basis, watched);
            let stop = Arc::clone(&task.stop);
            tasks.insert(stage_id, task);
            let place = (self.clone(), stage_id);
            Some(TaskTurn {
                latest,
                stop,
                place,
                before,
            })
        })
    }

    /// 지금 하는 중인 단계들의 번호.
    pub fn running(&self) -> HashSet<i64> {
        self.change(|tasks| {
            let running = tasks.iter().filter(|(_, task)| task.is_running());
            running.map(|(stage_id, _)| *stage_id).collect()
        })
    }

    /// 이 단계에서 하는 일을 마지막 알림부터 본다. 하는 중이 아니면 마지막 실패를 보고, 그것도 아니면 없다.
    pub fn watch(
        &self,
        stage_id: i64,
    ) -> Option<Watching<impl Stream<Item = Notice> + Send + use<>>> {
        let task = self.last(stage_id)?;
        if !task.is_running() && !task.is_failed() {
            return None;
        }
        let Task {
            basis, mut latest, ..
        } = task;
        latest.mark_changed();
        let notices = notices_in(latest);
        Some(Watching { basis, notices })
    }

    /// 이 단계에서 하는 일을 멈추고, 끝날 때까지 기다린다. 하는 중이 아니면 아무것도 하지 않는다.
    pub async fn stop(&self, stage_id: i64) {
        let Some(mut task) = self.last(stage_id) else {
            return;
        };
        task.stop.notify_one();
        // 끝을 알리지 못하고 죽은 일도 끝난 것이다.
        let _ = task.latest.wait_for(Notice::is_end).await;
    }

    /// 이 단계에서 마지막으로 시작한 일.
    fn last(&self, stage_id: i64) -> Option<Task> {
        self.change(|tasks| tasks.get(&stage_id).cloned())
    }

    /// 일들을 보거나 바꾼다. 넣고 꺼내는 것뿐이라, 잠금을 쥔 채 죽은 작업이 있어도 이어 쓴다.
    fn change<Changed>(&self, change: impl FnOnce(&mut HashMap<i64, Task>) -> Changed) -> Changed {
        change(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

impl Task {
    /// 이제 시작하는 일.
    fn new(basis: &'static str, latest: Receiver<Notice>) -> Self {
        Self {
            basis,
            latest,
            stop: Arc::default(),
        }
    }

    /// 아직 하는 중인가. 끝을 알리지 못하고 죽은 일은 하는 중이 아니다.
    fn is_running(&self) -> bool {
        self.latest.has_changed().is_ok() && !self.latest.borrow().is_end()
    }

    /// 실패로 끝났는가.
    fn is_failed(&self) -> bool {
        matches!(*self.latest.borrow(), Notice::Failed(_))
    }
}

impl TaskTurn {
    /// 지금부터 오는 알림들.
    pub fn notices(&self) -> impl Stream<Item = Notice> + Send + use<> {
        notices_in(self.latest.subscribe())
    }

    /// 진행을 알린다.
    pub fn tell(&self, progress: Progress) {
        self.latest.send_replace(Notice::Progress(progress));
    }

    /// 이것을 기다린다. 그사이 사람이 멈추면 버리고 `None` 을 돌려준다.
    /// 버려도 되는 것만 맡긴다. 저장처럼 시작했으면 끝내야 하는 일은 맡기지 않는다.
    pub async fn unless_stopped<Output>(
        &self,
        waiting: impl Future<Output = Output>,
    ) -> Option<Output> {
        tokio::select! {
            // 둘 다 됐으면 멈춘 것이 먼저다.
            biased;
            () = self.stop.notified() => None,
            output = waiting => Some(output),
        }
    }

    /// 시작하지 못해 차례를 돌려준다. 앞서 한 일의 실패가 다시 보인다.
    pub fn give_back(self) {
        let (tasks, stage_id) = &self.place;
        tasks.change(|tasks| match &self.before {
            Some(before) => tasks.insert(*stage_id, before.clone()),
            None => tasks.remove(stage_id),
        });
        // 그사이 이어 보던 창에는 까닭 없이 끝났다고만 알린다.
        self.latest.send_replace(Notice::Stopped);
    }

    /// 일을 끝낸다. 끝이 보이면 이 단계에서 바로 다시 시작할 수 있다.
    pub fn finish(self, end: Notice) {
        self.latest.send_replace(end);
    }
}

/// 아직 보지 않은 알림들. 늦게 읽으면 그사이의 진행은 건너뛰고 마지막 것만 온다.
fn notices_in(latest: Receiver<Notice>) -> impl Stream<Item = Notice> + Send + use<> {
    stream::unfold(Some(latest), async |latest| {
        let mut latest = latest?;
        latest.changed().await.ok()?;
        let notice = latest.borrow_and_update().clone();
        let goes_on = !notice.is_end();
        Some((notice, goes_on.then_some(latest)))
    })
}
