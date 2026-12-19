use std::collections::HashMap;

#[derive(Default)]
pub struct Desk {
    next: u64,
    open: HashMap<String, String>,
}

impl Desk {
    pub fn reply(&mut self, user: &str, text: &str) -> String {
        let (command, arg) = text.split_once(' ').unwrap_or((text, ""));
        match command {
            "!queue" | "!close" if user != "77" => "Staff only".into(),
            "!queue" => format!("Open: {}", self.open.len()),
            "!close" => match self.open.remove(arg) {
                Some(_) => format!("Closed #{arg}"),
                None => "No such open case".into(),
            },
            "!report" if matches!(arg, "spam" | "abuse") => {
                if let Some((id, _)) = self.open.iter().find(|(_, owner)| *owner == user) {
                    return format!("Already open #{id}");
                }
                self.next += 1;
                self.open.insert(self.next.to_string(), user.into());
                format!("Opened #{} ({arg})", self.next)
            }
            _ => "Use !report spam or !report abuse".into(),
        }
    }
}
