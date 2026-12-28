mod llm;
mod model;
mod state_mc;

use llm::{LlmClient, LlmConfig};
use model::{Message, Role};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let config = LlmConfig::read_env()?;
    let client = LlmClient::new(config);

    let messages = vec![Message::role_new_message(
        Role::User,
        "你好，用一句话介绍你自己",
    )];

    let reply = client.chat(&messages).await?;

    if let Some(text) = reply.content {
        println!("AI: {}", text);
    } else {
        println!("AI 返回了空内容");
    }

    Ok(())
}