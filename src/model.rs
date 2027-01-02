// model.rs —— 数据模型：消息与对话历史（状态机的唯一事实来源 SSOT）
use serde::{Deserialize, Serialize};

/// 外部事件：用户输入 / 空闲心跳（P2 会加 TaskDone 等）
#[derive(Debug, Clone)]
pub enum Event {
    UserInput(String),
    IdleTick,
}

/// 消息角色；serde 小写序列化（system/user/assistant/tool），符合 OpenAI 协议
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

/// 一条消息；content 用 Option（工具调用等消息可能无文本内容）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: Role,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

impl Message {
    /// 便捷构造：role + 文本内容
    pub(crate) fn role_new_message(role: Role, content: impl Into<String>) -> Self {
        Self{
            role,
            content: Some(content.into()),
        }
    }
}

/// 对话历史：状态机据此判断"该谁干活"（对话即状态）
#[derive(Debug, Clone)]
pub struct Conversation {
    messages: Vec<Message>,
}

impl Conversation {
    /// 新建对话：首条自动插入 system prompt
    pub fn new(system_prompt: impl Into<String>) -> Self {
        let prompt = Message::role_new_message(Role::System, system_prompt.into());
        Self {
            messages: vec![prompt],
        }
    }
    
    /// 追加一条消息（仅 crate 内可用：防止外部随意改历史）
    pub(crate) fn push(&mut self, msg: Message) {
        self.messages.push(msg);
    }
    
    /// 只读查看对话历史（slice）
    pub(crate) fn messages(&self) -> &[Message] {
        &self.messages
    }
}