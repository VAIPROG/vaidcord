use std::collections::{HashMap, VecDeque};

#[derive(Default)]
pub struct Club {
    scores: HashMap<String, u64>,
    loans: HashMap<String, String>,
    votes: HashMap<String, String>,
    tasks: HashMap<String, VecDeque<String>>,
}
impl Club {
    pub fn reply(&mut self, user: &str, text: &str) -> String {
        let (command, arg) = text.split_once(' ').unwrap_or((text, ""));
        match command {
            "!echo" if !arg.is_empty() => arg.into(),
            "!play" if matches!(arg, "" | "reset") => {
                let score = self.scores.entry(user.into()).or_default();
                *score = if arg == "reset" { 0 } else { *score + 1 };
                format!("Score: {score}")
            }
            "!book" => self.book(user, arg),
            "!pizza" if matches!(arg, "olive" | "mushroom") => {
                self.votes.insert(user.into(), arg.into());
                let olives = self
                    .votes
                    .values()
                    .filter(|v| v.as_str() == "olive")
                    .count();
                format!("Mushroom {} • Olive {olives}", self.votes.len() - olives)
            }
            "!todo" => {
                let queue = self.tasks.entry(user.into()).or_default();
                if let Some(task) = arg.strip_prefix("add ").filter(|t| !t.trim().is_empty()) {
                    queue.push_back(task.into());
                } else if arg == "done" {
                    queue.pop_front();
                } else {
                    return "Use !todo add TASK or !todo done".into();
                }
                queue
                    .front()
                    .map_or_else(|| "All done!".into(), |task| format!("Next: {task}"))
            }
            "!help" => suggest(arg),
            _ => "Try !echo, !play, !book, !pizza, !todo or !help".into(),
        }
    }
    fn book(&mut self, user: &str, arg: &str) -> String {
        let (action, title) = arg.split_once(' ').unwrap_or_default();
        match action {
            "borrow" if self.loans.contains_key(title) => "Already checked out".into(),
            "borrow" if !title.trim().is_empty() => {
                self.loans.insert(title.into(), user.into());
                format!("Enjoy {title}")
            }
            "return" if self.loans.get(title).is_some_and(|owner| owner == user) => {
                self.loans.remove(title);
                "Returned".into()
            }
            "return" => "Not your loan".into(),
            _ => "Use !book borrow TITLE or !book return TITLE".into(),
        }
    }
}

// Match a single adjacent transposition in a short ASCII command.
fn suggest(word: &str) -> String {
    let mut letters = word.as_bytes().to_vec();
    for candidate in ["join", "leave", "count"] {
        if candidate == word {
            return format!("Try !{candidate}");
        }
        if word.len() != candidate.len() {
            continue;
        }
        for i in 1..letters.len() {
            letters.swap(i - 1, i);
            if letters == candidate.as_bytes() {
                return format!("Try !{candidate}");
            }
            letters.swap(i - 1, i);
        }
    }
    "Try !join, !leave or !count".into()
}
