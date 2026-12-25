pub fn heading(text: &str) -> String {
    format!("# {text}")
}

pub fn subheading(text: &str) -> String {
    format!("## {text}")
}

pub fn subtext(text: &str) -> String {
    format!("-# {text}")
}

pub fn bullets(items: &[&str]) -> String {
    items
        .iter()
        .map(|item| format!("- {item}"))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn numbered(items: &[&str]) -> String {
    items
        .iter()
        .enumerate()
        .map(|(i, item)| format!("{}. {item}", i + 1))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn escape_markdown(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for char in text.chars() {
        match char {
            '\\' | '*' | '_' | '`' | '~' | '|' | '>' => {
                escaped.push('\\');
                escaped.push(char);
            }
            _ => escaped.push(char),
        }
    }
    escaped
}

pub fn bold(text: impl AsRef<str>) -> String {
    format!("**{}**", text.as_ref())
}

pub fn italic(text: impl AsRef<str>) -> String {
    format!("*{}*", text.as_ref())
}

pub fn inline_code(text: impl AsRef<str>) -> String {
    format!("`{}`", text.as_ref().replace('`', "\\`"))
}

pub fn code_block(code: impl AsRef<str>, language: impl AsRef<str>) -> String {
    let escaped = code.as_ref().replace("```", "\\`\\`\\`");
    let language = language.as_ref();
    if language.is_empty() {
        format!("```\n{escaped}\n```")
    } else {
        format!("```{language}\n{escaped}\n```")
    }
}

pub fn mention_user(user_id: impl AsRef<str>) -> String {
    format!("<@{}>", user_id.as_ref())
}

pub fn mention_channel(channel_id: impl AsRef<str>) -> String {
    format!("<#{}>", channel_id.as_ref())
}

pub fn mention_role(role_id: impl AsRef<str>) -> String {
    format!("<@&{}>", role_id.as_ref())
}

pub fn underline(text: &str) -> String {
    format!("__{text}__")
}
pub fn strikethrough(text: &str) -> String {
    format!("~~{text}~~")
}
pub fn spoiler(text: &str) -> String {
    format!("||{text}||")
}
pub fn quote(text: &str) -> String {
    format!("> {}", text.replace('\n', "\n> "))
}
pub fn relative_time(seconds: i64) -> String {
    format!("<t:{seconds}:R>")
}
pub fn message_link(guild: &str, channel: &str, message: &str) -> String {
    format!("https://discord.com/channels/{guild}/{channel}/{message}")
}
/// Unix milliseconds. Divide by 1000 for Discord timestamps.
pub fn snowflake_time_ms(id: u64) -> i64 {
    (id >> 22) as i64 + 1420070400000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_discord_markdown() {
        assert_eq!(snowflake_time_ms(0), 1420070400000);
        assert_eq!(snowflake_time_ms(u64::MAX), 5818116911103);
        assert_eq!(bold("ok"), "**ok**");
        assert_eq!(mention_channel("123"), "<#123>");
        assert_eq!(escape_markdown("*hi*"), "\\*hi\\*");
    }
}
