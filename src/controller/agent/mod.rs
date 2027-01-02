mod discovery;
pub mod model_advisor;
pub(crate) mod multi_chat;
pub(crate) mod prompt;
mod runtime;

pub use discovery::{discover_models, reload_agents_config};
pub use prompt::{build_slash_prompt, send_agent_message};
#[allow(unused_imports)]
pub use runtime::parse_agent_step;
pub use runtime::{approve_pending_action, poll_agent, reject_pending_action, rollback_last_agent_changeset};
