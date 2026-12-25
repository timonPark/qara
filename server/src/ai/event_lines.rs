/// `text/event-stream` 으로 오는 바이트를 이벤트로 나눈다. 이벤트나 글자의 중간에서 끊겨 와도 된다.
/// 이벤트의 이름은 버린다. 부르는 회사들은 종류를 `data` 안에도 적는다.
#[derive(Default)]
pub struct EventLines {
    /// 아직 줄이 끝나지 않은 바이트.
    rest: Vec<u8>,
    /// 아직 끝나지 않은 이벤트의 `data` 줄들.
    event: Vec<String>,
}

impl EventLines {
    /// 새로 온 바이트를 더하고, 그것으로 끝난 이벤트들의 `data` 를 돌려준다.
    pub fn push(&mut self, bytes: &[u8]) -> Vec<String> {
        self.rest.extend_from_slice(bytes);
        let end = self.rest.iter().rposition(|byte| *byte == b'\n');
        let Some(end) = end else {
            return Vec::new();
        };
        let lines: Vec<u8> = self.rest.drain(..=end).collect();
        let lines = lines[..end].split(|byte| *byte == b'\n');
        lines.filter_map(|line| self.read_line(line)).collect()
    }

    /// 줄 하나를 읽는다. 빈 줄이면 이벤트가 끝난 것이다. `data` 가 아닌 줄은 넘긴다.
    fn read_line(&mut self, line: &[u8]) -> Option<String> {
        let line = String::from_utf8_lossy(line.strip_suffix(b"\r").unwrap_or(line));
        if line.is_empty() {
            let event = std::mem::take(&mut self.event);
            return (!event.is_empty()).then(|| event.join("\n"));
        }
        if let Some(data) = line.strip_prefix("data:") {
            let data = data.strip_prefix(' ').unwrap_or(data);
            self.event.push(data.to_owned());
        }
        None
    }
}
