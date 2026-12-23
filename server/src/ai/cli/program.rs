use std::env;
use std::os::unix::fs::PermissionsExt;
use std::path::{self, Path, PathBuf};

use super::Cli;

impl Cli {
    /// 실행 파일. 사용자가 그사이 설치했을 수 있으므로 기억해 두지 않고 쓸 때마다 찾는다.
    /// `.env` 에 경로를 정했으면 그것만 본다.
    pub(super) fn program(&self) -> Option<PathBuf> {
        match self.env.get(self.spec.path_variable) {
            Some(chosen) => path::absolute(chosen).ok().filter(|path| is_program(path)),
            None => self.search_path(),
        }
    }

    /// `PATH` 의 폴더에서 찾는다. 서버를 켠 폴더에 따라 달라지는 상대경로는 건너뛴다.
    fn search_path(&self) -> Option<PathBuf> {
        let folders = env::split_paths(self.env.get("PATH")?);
        let programs = folders.map(|folder| folder.join(self.spec.name));
        programs
            .filter(|program| program.is_absolute())
            .find(|program| is_program(program))
    }
}

/// 실행할 수 있는 파일인가.
fn is_program(path: &Path) -> bool {
    path.metadata()
        .is_ok_and(|file| file.is_file() && file.permissions().mode() & 0o111 != 0)
}
