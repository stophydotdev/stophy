use serde_json::Value;

#[test]
fn recorded_agent_answers_keep_the_payload() -> anyhow::Result<()> {
    for (kind, field) in [("search", "web"), ("scrape", "markdown")] {
        let path = format!("../../docs/scripts/responses/{kind}.json");
        let mut recording: Value = serde_json::from_reader(std::fs::File::open(path)?)?;
        let reply = recording["response"].take();
        let answer = stophy::agent_answer(kind, reply.clone());
        assert!(!reply["data"][field].is_null());
        assert_eq!(answer[field], reply["data"][field]);
    }
    Ok(())
}

#[test]
fn a_scrape_answer_without_is_truncated_reads_and_writes_back_without_it() -> anyhow::Result<()> {
    let recording: Value = serde_json::from_reader(std::fs::File::open(
        "../../docs/scripts/responses/scrape.json",
    )?)?;
    let answer: stophy::ScrapeResponse = serde_json::from_value(recording["response"].clone())?;
    let written = serde_json::to_value(&answer)?;
    assert_eq!(
        written["data"]["markdown"],
        recording["response"]["data"]["markdown"]
    );
    assert!(written["data"].get("isTruncated").is_none());
    Ok(())
}
