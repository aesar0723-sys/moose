use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub enum Event {
    UserInput(String),
    IdleTick,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: Role,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

impl Message {
    pub(crate) fn role_new_message(role: Role, content: impl Into<String>) -> Self {
        Self{
            role,
            content: Some(content.into()),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Conversation {
        messages: Vec<Message>,  
}

impl Conversation {
    pub fn new(system_prompt: impl Into<String>) -> Self {
        let prompt = Message::role_new_message(Role::System, system_prompt.into());
        Self {
            messages: vec![prompt],
        }
    }
    
    pub(crate) fn push(&mut self, msg: Message) {
        self.messages.push(msg);
    }
    
    pub(crate) fn messages(&self) -> &[Message] {
        &self.messages
    }
}