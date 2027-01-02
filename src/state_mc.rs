//! state_mc.rs —— 内层引擎：Goose 式"对话即状态"调度器

use crate::model::{Conversation, Role};
use crate::llm::LlmClient;

/// 操作契约：只看对话决定"该不该干"，干活时把结果写回对话
#[async_trait::async_trait]
trait Operation {
    fn should_run(&self, conversation: &Conversation) -> bool;
    async fn execute(
           &self,
           conversation: &mut Conversation,
           client: &LlmClient,
       ) -> Result<(), Box<dyn std::error::Error>>;
}

/// P1 唯一操作：调 LLM 生成回复（client 由外部传入，本结构体不持有）
#[derive(Debug, Clone)]
struct LlmOp {}

#[async_trait::async_trait]
impl Operation for LlmOp {
    /// 最后一条是 User 或 Tool → 该 LLM 说话了
    fn should_run(&self, conversation: &Conversation) -> bool {
        let last_role = conversation.messages().last().map(|msg| &msg.role);
        matches!(last_role, Some(Role::User) | Some(Role::Tool))
        
    }
    
    /// 拿消息 → 调 LLM → 写回对话
    async fn execute(
           &self,
           conversation: &mut Conversation,
           client: &LlmClient,
       ) -> Result<(), Box<dyn std::error::Error>>{
           let reply = client.chat(conversation.messages()).await?;
           conversation.push(reply);
           Ok(())
    }
}

/// 调度主循环：扫清单 → 命中就执行 → 回顶部重扫；无人认领则收工
pub async fn run(
    conversation: &mut Conversation,
    client: &LlmClient,
) -> Result<(), Box<dyn std::error::Error>> {
    let ops = vec![LlmOp {}]; // P1 清单，将来加 ToolOp 再升级成 Box<dyn Operation>
    
    loop {
        let mut matched = false; // 本轮有没有人干活；放 loop 内，每轮重置
        for op in &ops {
            if op.should_run(conversation) {
                op.execute(conversation, client).await?;
                matched = true;
                break; // 跳出 for → 回 loop 顶部重扫（不是收工）
            }
        }    
        if !matched { break; } // 全表无人认领 → 收工
    }
    
    Ok(())
}