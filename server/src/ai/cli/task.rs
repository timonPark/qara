use std::io;
use std::path::Path;

use futures_util::future::BoxFuture;

/// CLI 에 한 번 시킬 일.
pub struct Task {
    pub arguments: Vec<String>,
    /// 표준 입력으로 넘길 것. 글은 인자가 아니라 여기로 넘긴다.
    pub input: String,
    pub cleanup: Option<Cleanup>,
}

/// CLI 가 남긴 것을 치우는 일. 끝까지 갔든 도중에 멈췄든, 프로세스가 끝난 뒤에 한 번 한다.
pub struct Cleanup {
    /// 표준 출력의 한 줄에서 치울 것의 이름을 찾는다. 처음 찾은 것을 쓴다.
    pub find: fn(&str) -> Option<String>,
    /// 찾은 이름으로 치운다. 찾지 못했으면 `None` 을 받는다.
    pub run: Box<dyn FnOnce(Option<String>) -> BoxFuture<'static, ()> + Send>,
}

impl Task {
    /// 이 인자로 실행해 이것을 넘긴다.
    pub fn new(arguments: &[&str], input: String) -> Self {
        let arguments = arguments.iter().map(|&argument| argument.to_owned());
        Self {
            arguments: arguments.collect(),
            input,
            cleanup: None,
        }
    }

    /// 폴더에 아무것도 두지 않고 시킨다.
    pub fn in_empty_folder(self) -> impl Prepare {
        move |_: &Path| Ok(self)
    }

    /// 끝난 뒤 이렇게 치우는 일.
    pub fn with_cleanup(self, cleanup: Cleanup) -> Self {
        let cleanup = Some(cleanup);
        Self { cleanup, ..self }
    }
}

/// 실행할 빈 폴더를 받아 시킬 일을 만든다. 그 폴더에 파일을 두거나 경로를 인자에 넣을 수 있다.
pub trait Prepare: FnOnce(&Path) -> io::Result<Task> + Send + 'static {}

impl<Function: FnOnce(&Path) -> io::Result<Task> + Send + 'static> Prepare for Function {}
