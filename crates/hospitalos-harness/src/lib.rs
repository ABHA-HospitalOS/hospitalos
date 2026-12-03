//! HospitalOS agent harness — core contracts.
//!
//! The harness is the deterministic code around a non-deterministic model:
//! it owns the loop, executes tools, enforces limits and records what happened.
//! The model only ever *proposes* actions; the harness decides whether they run.

use std::collections::HashMap;
use std::fmt;

/// One entry in the conversation the harness sends to a model.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    System(String),
    User(String),
    Assistant(String),
    ToolResult { tool: String, output: String },
}

/// What a model can ask the harness to do next.
#[derive(Debug, Clone, PartialEq)]
pub enum ModelAction {
    CallTool { tool: String, input: String },
    FinalAnswer(String),
}

/// Abstraction over any LLM backend (hosted API, local model, test mock).
pub trait ModelProvider {
    fn next_action(&mut self, history: &[Message]) -> Result<ModelAction, HarnessError>;
}

/// A capability the harness can execute on the model's behalf.
pub trait Tool {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn call(&self, input: &str) -> Result<String, HarnessError>;
}

#[derive(Debug, Clone, PartialEq)]
pub enum HarnessError {
    UnknownTool(String),
    ToolFailed { tool: String, reason: String },
    StepLimitExceeded(usize),
    Model(String),
}

impl fmt::Display for HarnessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownTool(t) => write!(f, "model requested unknown tool `{t}`"),
            Self::ToolFailed { tool, reason } => write!(f, "tool `{tool}` failed: {reason}"),
            Self::StepLimitExceeded(n) => write!(f, "agent did not finish within {n} steps"),
            Self::Model(e) => write!(f, "model error: {e}"),
        }
    }
}

impl std::error::Error for HarnessError {}

/// Result of a completed run: the answer plus the full trace for auditing.
#[derive(Debug)]
pub struct RunOutcome {
    pub answer: String,
    pub steps: usize,
    pub history: Vec<Message>,
}

/// Minimal synchronous agent loop: model proposes, harness executes, repeat.
pub struct Agent<M: ModelProvider> {
    model: M,
    tools: HashMap<String, Box<dyn Tool>>,
    system_prompt: String,
    max_steps: usize,
}

impl<M: ModelProvider> Agent<M> {
    pub fn new(model: M, system_prompt: impl Into<String>) -> Self {
        Self {
            model,
            tools: HashMap::new(),
            system_prompt: system_prompt.into(),
            max_steps: 8,
        }
    }

    pub fn with_max_steps(mut self, n: usize) -> Self {
        self.max_steps = n;
        self
    }

    pub fn register_tool(&mut self, tool: Box<dyn Tool>) {
        self.tools.insert(tool.name().to_string(), tool);
    }

    pub fn run(&mut self, task: &str) -> Result<RunOutcome, HarnessError> {
        let mut history = vec![
            Message::System(self.system_prompt.clone()),
            Message::User(task.into()),
        ];

        for step in 1..=self.max_steps {
            match self.model.next_action(&history)? {
                ModelAction::FinalAnswer(answer) => {
                    history.push(Message::Assistant(answer.clone()));
                    return Ok(RunOutcome {
                        answer,
                        steps: step,
                        history,
                    });
                }
                ModelAction::CallTool { tool, input } => {
                    let t = self
                        .tools
                        .get(&tool)
                        .ok_or_else(|| HarnessError::UnknownTool(tool.clone()))?;
                    let output = t.call(&input)?;
                    history.push(Message::ToolResult { tool, output });
                }
            }
        }
        Err(HarnessError::StepLimitExceeded(self.max_steps))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Replays a fixed script of actions — lets us test the harness without an LLM.
    struct ScriptedModel(Vec<ModelAction>);
    impl ModelProvider for ScriptedModel {
        fn next_action(&mut self, _h: &[Message]) -> Result<ModelAction, HarnessError> {
            if self.0.is_empty() {
                return Err(HarnessError::Model("script exhausted".into()));
            }
            Ok(self.0.remove(0))
        }
    }

    struct Echo;
    impl Tool for Echo {
        fn name(&self) -> &str {
            "echo"
        }
        fn description(&self) -> &str {
            "returns its input"
        }
        fn call(&self, input: &str) -> Result<String, HarnessError> {
            Ok(input.to_string())
        }
    }

    fn call(tool: &str, input: &str) -> ModelAction {
        ModelAction::CallTool {
            tool: tool.into(),
            input: input.into(),
        }
    }

    #[test]
    fn runs_tool_then_answers() {
        let model = ScriptedModel(vec![
            call("echo", "hi"),
            ModelAction::FinalAnswer("done".into()),
        ]);
        let mut agent = Agent::new(model, "test");
        agent.register_tool(Box::new(Echo));
        let out = agent.run("say hi").unwrap();
        assert_eq!(out.answer, "done");
        assert_eq!(out.steps, 2);
        assert!(out.history.contains(&Message::ToolResult {
            tool: "echo".into(),
            output: "hi".into()
        }));
    }

    #[test]
    fn rejects_unknown_tool() {
        let mut agent = Agent::new(ScriptedModel(vec![call("delete_patient", "42")]), "test");
        assert_eq!(
            agent.run("x").unwrap_err(),
            HarnessError::UnknownTool("delete_patient".into())
        );
    }

    #[test]
    fn enforces_step_limit() {
        let script = (0..5).map(|_| call("echo", "loop")).collect();
        let mut agent = Agent::new(ScriptedModel(script), "test").with_max_steps(3);
        agent.register_tool(Box::new(Echo));
        assert_eq!(
            agent.run("x").unwrap_err(),
            HarnessError::StepLimitExceeded(3)
        );
    }
}
