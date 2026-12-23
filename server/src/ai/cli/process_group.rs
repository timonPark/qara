use rustix::process::{Pid, Signal, kill_process_group};
use tokio::process::Child;

/// CLI 와 그 자식 프로세스들. 끝내지 않고 버리면 그때 끝낸다. 서버가 꺼질 때도 남지 않는다.
/// 한 번 끝낸 뒤에는 신호를 보내지 않는다. 그 번호를 다른 프로세스가 다시 쓸 수 있다.
pub struct ProcessGroup(Option<Pid>);

impl ProcessGroup {
    /// 새 세션에서 도는 이 프로세스가 이끄는 묶음.
    pub fn led_by(child: &Child) -> Self {
        let id = child.id().and_then(|id| id.try_into().ok());
        Self(id.and_then(Pid::from_raw))
    }

    /// 스스로 끝내라고 한다.
    pub fn ask_to_stop(&self) {
        self.signal(Signal::TERM);
    }

    /// 강제로 끝낸다.
    pub fn end(&mut self) {
        self.signal(Signal::KILL);
        self.0 = None;
    }

    /// 묶음 전체에 신호를 보낸다. 이미 모두 끝났으면 아무 일도 없다.
    fn signal(&self, signal: Signal) {
        if let Some(leader) = self.0 {
            let _ = kill_process_group(leader, signal);
        }
    }
}

impl Drop for ProcessGroup {
    /// 정리를 마치지 못하고 버려졌다.
    fn drop(&mut self) {
        self.end();
    }
}
