// moose 入口：搭台（配置 + 对话）→ 交给 cli 唱戏
mod cli;
mod llm;
mod model;
mod state_mc;

use llm::{LlmClient, LlmConfig};
use model::Conversation;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 读 .env 里的 LLM_BASE_URL / LLM_API_KEY / LLM_MODEL_NAME
    dotenvy::dotenv().ok();
    let config = LlmConfig::read_env()?;
    let client = LlmClient::new(config);

    // 搭对话：首条是 system prompt（人设）
    let mut conversation = Conversation::new("你是一个友好的中文 AI 助手，回答简洁自然。");

    // 交给 cli：它负责读输入、跑状态机、显示回复，循环到用户退出
    cli::run(&mut conversation, &client).await?;

    Ok(())
}