use em_filter::{async_trait, AgentConfig, EmFilterError, Filter, FilterRunner};
use serde_json::{json, Value};

struct AdaParserAgent;

#[async_trait]
impl Filter for AdaParserAgent {
    async fn handle(&mut self, body: &str) -> Result<Value, EmFilterError> {
        tracing::info!(len = body.len(), "parsing ada source");
        let tree = adaparser::parse(body.to_string());
        let tree_val = serde_json::to_value(&tree)?;
        Ok(json!([{
            "type": "aleph_tree",
            "properties": {
                "source_language": "ada",
                "tree": tree_val
            }
        }]))
    }

    fn capabilities(&self) -> Vec<String> {
        vec!["parser".into(), "ada".into()]
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    FilterRunner::new("em_ada_parser", AdaParserAgent, AgentConfig::default())
        .run()
        .await
        .unwrap();
}
