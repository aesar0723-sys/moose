use serde::{Serialize, Deserialize};

use crate::model::Message;

#[derive(Debug, Clone)]
pub struct LlmConfig {
    base_url: String,
    api_key: String,
    model: String,
}

impl LlmConfig {
    pub fn read_env() -> Result<Self, std::env::VarError> {
        Ok(Self{
            base_url: std::env::var("LLM_BASE_URL")?,
            api_key: std::env::var("LLM_API_KEY")?,
            model: std::env::var("LLM_MODEL_NAME")?,
        })
    }
}

#[derive(Debug, Clone)]
pub struct LlmClient {
    http: reqwest::Client,
    config: LlmConfig,
}

impl LlmClient {
    pub fn new(config: LlmConfig) -> Self {
        Self {
            http: reqwest::Client::new(),
            config, 
        }
    }
    
    pub async fn chat(&self, messages: &[Message]) -> Result<Message, Box<dyn std::error::Error>> {
        let full_http = format!("{}/chat/completions", self.config.base_url);
        let request = ChatRequest {
            model: self.config.model.clone(),
            messages: messages.to_vec(),
            stream: false
        };
        let response = self.http
            .post(&full_http)
            .bearer_auth(&self.config.api_key)
            .json(&request)
            .send().await?
            .error_for_status()?
            .json::<ChatResponse>().await?;
        Ok(response.choices
            .into_iter()
            .next()
            .ok_or("回复响应出错")?
            .message)
    }
}

#[derive(Serialize)]
pub struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    stream: bool,
}
#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}