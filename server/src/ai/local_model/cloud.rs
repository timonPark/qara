/// 이름의 꼬리표가 클라우드 모델이라고 알리는가. 예: `gpt-oss:120b-cloud`, `glm-5:cloud`
/// 로그인한 Ollama 는 이런 모델에 보낸 글을 밖으로 넘긴다. 로컬 모델은 설정한 서버로만 보낸다고 약속했다.
pub fn is_cloud_name(model: &str) -> bool {
    let tag = model.rsplit_once(':').map(|(_, tag)| tag);
    let tag = tag.unwrap_or_default().to_ascii_lowercase();
    tag == "cloud" || tag.ends_with("-cloud")
}
