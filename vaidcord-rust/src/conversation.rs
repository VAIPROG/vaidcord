//! Opt-in message filtering and one in-memory form per conversation.
use crate::{Error, Event, ExtractBag, Next};
use serde_json::{Map, Value};

#[derive(Default, Clone)]
pub struct MessageGuard {
    pub channels: Vec<String>,
    pub prefix: String,
    pub allow_bots: bool,
}
impl MessageGuard {
    pub fn middleware(
        self,
    ) -> impl Fn(&Event, &ExtractBag, Next<'_>) -> Result<(), Error> + Send + Sync {
        move |event, bag, next| {
            if let Event::MessageCreate(m) = event
                && ((!self.allow_bots && m.author.bot)
                    || (!self.channels.is_empty() && !self.channels.contains(&m.channel_id))
                    || !m.content.starts_with(&self.prefix))
            {
                return Ok(());
            }
            next.run(event, bag)
        }
    }
}

/// Store one instance per user or channel/user pair. Finish resets the cursor.
#[derive(Debug, Clone)]
pub struct Form {
    steps: Vec<(String, String)>,
    current: Option<usize>,
    answers: Map<String, Value>,
}

impl Form {
    pub fn new(name: &str, steps: &[&str]) -> Result<Self, &'static str> {
        let valid = |s: &str| !s.trim().is_empty() && !s.contains(':');
        if !valid(name)
            || steps.is_empty()
            || steps
                .iter()
                .enumerate()
                .any(|(i, s)| !valid(s) || steps[..i].contains(s))
        {
            return Err("invalid form or duplicate step");
        }
        Ok(Self {
            steps: steps
                .iter()
                .map(|s| (s.to_string(), format!("{name}:{s}")))
                .collect(),
            current: None,
            answers: Map::new(),
        })
    }
    pub fn state(&self) -> Option<&str> {
        self.current.map(|i| self.steps[i].1.as_str())
    }
    pub fn data(&self) -> &Map<String, Value> {
        &self.answers
    }
    pub fn advance(&mut self) -> Option<&str> {
        let i = self.current.map_or(0, |i| i + 1);
        if i >= self.steps.len() {
            return None;
        }
        self.current = Some(i);
        self.state()
    }
    pub fn rewind(&mut self) -> Option<&str> {
        self.current = Some(self.current?.checked_sub(1)?);
        self.state()
    }
    pub fn capture(&mut self, value: impl Into<Value>) -> Result<Option<&str>, &'static str> {
        let i = self.current.ok_or("start the form first")?;
        self.answers.insert(self.steps[i].0.clone(), value.into());
        Ok(self.advance())
    }
    pub fn finish(&mut self) -> Map<String, Value> {
        self.current = None;
        std::mem::take(&mut self.answers)
    }
}
