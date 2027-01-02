// llm.rs —— LLM 客户端：OpenAI 兼容的 /chat/completions 接口
use serde::{Serialize, Deserialize};

use crate::model::Message;

/// 配置：从环境变量读（LLM_BASE_URL / LLM_API_KEY / LLM_MODEL_NAME）
#[derive(Debug, Clone)]
pub struct LlmConfig {
    base_url: String,
    api_key: String,
    model: String,
}

impl LlmConfig {
    /// 读环境变量建配置；缺任一变量会报 VarError
    pub fn read_env() -> Result<Self, std::env::VarError> {
        Ok(Self{
            base_url: std::env::var("LLM_BASE_URL")?,
            api_key: std::env::var("LLM_API_KEY")?,
            model: std::env::var("LLM_MODEL_NAME")?,
        })
    }
}

/// HTTP 客户端：持有一个 reqwest Client 和配置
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
    
    /// 发对话请求：把消息列表 POST 给 LLM，取回第一条回复消息
    /// 链式调用：post → bearer_auth → json → send → 检查状态码 → 解析 JSON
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
        // 从响应里取第一条 choice 的 message；没有则报错
        Ok(response.choices
            .into_iter()
            .next()
            .ok_or("回复响应出错")?
            .message)
    }
}

/// 请求体（Serialize → JSON）
#[derive(Serialize)]
pub struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    stream: bool,
}

/// 响应体（Deserialize ← JSON）
#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

/// 每个候选回复
#[derive(Deserialize)]
struct Choice {
    message: Message,
}