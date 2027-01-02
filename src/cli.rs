// cli.rs —— 表现层：读键盘 → 跑状态机 → 显示回复，循环到退出
use std::io::{self, Write};

use crate::llm::LlmClient;
use crate::model::{Conversation, Message, Role};
use crate::state_mc;

/// 交互循环：反复"读输入 → 跑大脑 → 打印回复"，直到用户输入 exit/quit 或按 Ctrl+D
pub async fn run(
    conversation: &mut Conversation,
    client: &LlmClient,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        // 显示提示符并立刻刷出（不刷会卡在缓冲区里看不见）
        print!("你: ");
        io::stdout().flush()?;

        // 读一行键盘输入；n==0 = 输入结束（Ctrl+D 等）→ 收工
        let mut input = String::new();
        let n = io::stdin().read_line(&mut input)?;
        if n == 0 { break; }

        // 去掉末尾换行；空行就跳过，继续读下一行
        let input = input.trim();
        if input.is_empty() { continue }

        // 用户主动退出
        if input == "exit" || input == "quit" { break }

        // 把这句话作为 User 消息写进对话
        conversation.push(Message::role_new_message(Role::User, input));

        // 跑大脑：状态机自己判断该让 LLM 说话，把回复写回对话
        state_mc::run(conversation, client).await?;

        // 打印最后一条消息（AI 回复）；拆两层 Option：有没有消息、有没有文字
        if let Some(last) = conversation.messages().last() {
            match &last.content {
                Some(text) => println!("模型: {}", text),
                None => println!("模型返回为空"),
            }
        }
    }
    Ok(())
}