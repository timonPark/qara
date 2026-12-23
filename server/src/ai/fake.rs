use std::iter;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use futures_util::stream::{self, Stream, StreamExt};
use serde::{Deserialize, Serialize};
use tokio::sync::watch::{Receiver, Sender};
use tokio::time::sleep;

use super::adapter::{Adapter, AdapterRequest, Signal, SignalLimits, Signals};
use super::failure::Failure;
use super::kinds::{Level, Method, Provider, Stage};

/// 실제 AI 대신 끼우는 연결 부품. 대본대로 답한다. 복사본은 대본과 기록을 함께 쓴다.
#[derive(Clone, Default)]
pub struct FakeAi {
    scripts: Arc<Mutex<Vec<Arc<Script>>>>,
    calls: Arc<Mutex<Vec<CallRecord>>>,
    releases: Sender<()>,
    limits: SignalLimits,
}

/// 받은 호출 하나의 기록. API 키는 남기지 않는다.
#[derive(Clone, Debug, Serialize)]
pub struct CallRecord {
    pub provider: Provider,
    pub method: Method,
    pub model: Option<String>,
    pub base_url: Option<String>,
    pub level: Option<Level>,
    pub stage: Option<Stage>,
    pub prompt: String,
    /// 답이 끝나기 전에 받는 쪽이 멈췄는가.
    pub stopped: bool,
}

impl From<AdapterRequest> for CallRecord {
    fn from(request: AdapterRequest) -> Self {
        Self {
            provider: request.provider,
            method: request.method,
            model: request.connection.model,
            base_url: request.connection.base_url,
            level: request.level,
            stage: request.stage,
            prompt: request.prompt,
            stopped: false,
        }
    }
}

/// 아직 끝나지 않은 호출. 끝내지 않고 버리면 도중에 멈춘 것으로 기록한다.
struct OngoingCall {
    calls: Arc<Mutex<Vec<CallRecord>>>,
    index: usize,
    finished: bool,
}

impl OngoingCall {
    /// 답이 끝까지 갔다.
    fn finish(mut self) {
        self.finished = true;
    }
}

impl Drop for OngoingCall {
    /// 끝까지 가지 않았으면 멈춘 것으로 적는다.
    fn drop(&mut self) {
        if !self.finished {
            lock(&self.calls)[self.index].stopped = true;
        }
    }
}

/// 가짜 AI 가 할 답 하나.
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Script {
    /// 있으면 이 단계 종류의 호출에만 쓴다.
    pub stage: Option<Stage>,
    /// 있으면 보낸 글에 이 글귀가 있는 호출에만 쓴다.
    pub contains: Option<String>,
    /// 차례로 내보낼 조각들.
    pub chunks: Vec<String>,
    /// 첫 조각까지 기다리는 시간.
    pub first_delay_ms: u64,
    /// 조각과 조각, 마지막 조각과 끝 사이에 기다리는 시간.
    pub interval_ms: u64,
    /// 조각을 모두 내보낸 뒤 풀어 줄 때까지 끝내지 않는다.
    pub hold: bool,
    /// 있으면 조각을 모두 내보낸 뒤 이 실패로 끝난다. 없으면 온전히 끝난다.
    pub failure: Option<Failure>,
}

impl Script {
    /// 대본을 정하지 않은 호출에 하는 답.
    fn short() -> Self {
        Self {
            chunks: ["가짜 ", "AI의 ", "답입니다."].map(str::to_owned).into(),
            ..Self::default()
        }
    }

    /// 이 호출에 쓰는 대본인가. 조건이 없으면 모든 호출에 쓴다.
    fn matches(&self, request: &AdapterRequest) -> bool {
        let same_stage = self.stage.is_none() || self.stage == request.stage;
        let has_text = |text: &String| request.prompt.contains(text);
        same_stage && self.contains.as_ref().is_none_or(has_text)
    }
}

impl FakeAi {
    /// 한도 시간이 이것인 가짜 AI.
    pub fn with_limits(limits: SignalLimits) -> Self {
        Self {
            limits,
            ..Self::default()
        }
    }

    /// 대본을 모두 이것들로 바꾼다. 앞 대본으로 멈춰 있던 답은 이어 간다.
    pub fn set_scripts(&self, scripts: Vec<Script>) {
        *lock(&self.scripts) = scripts.into_iter().map(Arc::new).collect();
        self.release();
    }

    /// 이미 부른 답을 모두 이어 가게 한다. 이 뒤에 부르는 답은 다시 멈추므로, 기록에 호출이 보인 뒤에 푼다.
    pub fn release(&self) {
        self.releases.send_replace(());
    }

    /// 지금까지 받은 호출들.
    pub fn calls(&self) -> Vec<CallRecord> {
        lock(&self.calls).clone()
    }

    /// 호출을 기록하고, 끝까지 갔는지 지켜볼 것을 돌려준다.
    fn record(&self, request: AdapterRequest) -> OngoingCall {
        let mut calls = lock(&self.calls);
        calls.push(CallRecord::from(request));
        OngoingCall {
            calls: Arc::clone(&self.calls),
            index: calls.len() - 1,
            finished: false,
        }
    }

    /// 이 호출에 쓸 대본. 조건에 맞는 것이 없으면 짧은 기본 답이다.
    fn script_for(&self, request: &AdapterRequest) -> Arc<Script> {
        let scripts = lock(&self.scripts);
        let script = scripts.iter().find(|script| script.matches(request));
        script.cloned().unwrap_or_else(|| Arc::new(Script::short()))
    }

    /// 연결 목록에 끼울 수 있는 모양으로 바꾼다.
    pub fn into_adapter(self) -> Arc<dyn Adapter> {
        Arc::new(self)
    }
}

impl Adapter for FakeAi {
    fn limits(&self) -> SignalLimits {
        self.limits
    }

    fn call(&self, request: AdapterRequest) -> Signals {
        let script = self.script_for(&request);
        let call = self.record(request);
        let chunks = say(&script);
        let end = end(script, self.releases.subscribe(), call);
        chunks.chain(stream::once(end)).boxed()
    }
}

/// 대본의 조각들을 간격을 두고 흘려보낸다.
fn say(script: &Script) -> impl Stream<Item = Signal> + use<> {
    let first = Duration::from_millis(script.first_delay_ms);
    let interval = Duration::from_millis(script.interval_ms);
    let delays = iter::once(first).chain(iter::repeat(interval));
    let chunks = script.chunks.clone().into_iter().zip(delays);
    stream::iter(chunks).then(async |(text, delay)| {
        sleep(delay).await;
        Signal::Chunk(text)
    })
}

/// 조각을 모두 내보낸 뒤 대본대로 끝낸다. `released` 는 부른 뒤에 풀어 준 것을 알린다.
async fn end(script: Arc<Script>, mut released: Receiver<()>, call: OngoingCall) -> Signal {
    let delay = if script.chunks.is_empty() {
        script.first_delay_ms
    } else {
        script.interval_ms
    };
    sleep(Duration::from_millis(delay)).await;
    if script.hold {
        // 가짜 AI 가 사라지면 풀어 줄 사람도 없으니 그대로 끝낸다.
        let _ = released.changed().await;
    }
    call.finish();
    script.failure.map_or(Signal::Done, Signal::Failed)
}

/// 함께 쓰는 값을 잠그고 꺼낸다.
fn lock<Value>(shared: &Mutex<Value>) -> MutexGuard<'_, Value> {
    shared.lock().expect("잠근 채로 멈춘 곳이 없다")
}
