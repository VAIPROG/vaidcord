use crate::{
    Client, Error,
    resources::{SearchGuildMessagesQuery, SearchThreadsQuery},
};
use serde_json::Value;
use std::time::Duration;

async fn ready<F: Future<Output = Result<Value, Error>>>(
    mut fetch: impl FnMut() -> F,
) -> Result<Value, Error> {
    let mut remaining = 10;
    for attempt in 0..4 {
        let page = fetch().await?;
        if page.get("documents_indexed").is_none() || page.get("retry_after").is_none() {
            return Ok(page);
        }
        let delay = page["retry_after"]
            .as_u64()
            .ok_or_else(|| Error::Other("invalid search retry_after".into()))?;
        if attempt == 3 || delay > remaining {
            break;
        }
        remaining -= delay;
        tokio::time::sleep(Duration::from_secs(delay)).await;
    }
    Err(Error::Other("Discord search index is still pending".into()))
}

impl Client {
    /// Retry pending indexes up to three times with a total sleep budget of ten seconds.
    pub async fn search_guild_messages_ready(
        &self,
        guild: u64,
        query: &SearchGuildMessagesQuery,
    ) -> Result<Value, Error> {
        ready(|| self.search_guild_messages(guild, query)).await
    }
    pub async fn search_threads_ready(
        &self,
        channel: u64,
        query: &SearchThreadsQuery,
    ) -> Result<Value, Error> {
        ready(|| self.search_threads(channel, query)).await
    }
}

impl Client {
    /// Stream matching message objects. Limit is the total unique hits (default 100).
    pub fn iter_search_hits(
        &self,
        guild: u64,
        mut query: SearchGuildMessagesQuery,
    ) -> impl futures_util::Stream<Item = Result<Value, Error>> + '_ {
        use std::collections::{HashSet, VecDeque};
        let limit = query.limit.take().unwrap_or(100);
        let start = query.offset.unwrap_or_default();
        let state = (
            query,
            HashSet::<String>::new(),
            VecDeque::<Value>::new(),
            false,
        );
        futures_util::stream::try_unfold(
            state,
            move |(mut opts, mut seen, mut buffer, mut done)| async move {
                if start > 9975 {
                    return Err(Error::Other("invalid search offset".into()));
                }
                loop {
                    if seen.len() as u64 >= limit {
                        return Ok(None);
                    }
                    if let Some(hit) = buffer.pop_front() {
                        let id = hit["id"]
                            .as_str()
                            .ok_or_else(|| Error::Other("search hit missing ID".into()))?;
                        if seen.insert(id.to_owned()) {
                            return Ok(Some((hit, (opts, seen, buffer, done))));
                        }
                        continue;
                    }
                    if done {
                        return Ok(None);
                    }
                    let offset = opts.offset.unwrap_or_default();
                    opts.limit = Some(25.min(limit - seen.len() as u64));
                    let page = self.search_guild_messages_ready(guild, &opts).await?;
                    #[derive(serde::Deserialize)]
                    struct Page {
                        messages: Vec<Vec<Value>>,
                        total_results: u64,
                    }
                    let page: Page = serde_json::from_value(page)?;
                    let cursor = offset + page.messages.len() as u64;
                    done =
                        page.messages.is_empty() || cursor >= page.total_results || cursor > 9975;
                    opts.offset = Some(cursor);
                    buffer.extend(
                        page.messages
                            .into_iter()
                            .flatten()
                            .filter(|row| row["hit"] == true),
                    );
                }
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[tokio::test]
    async fn bounded_index_retries() {
        let mut calls = 0;
        let result = ready(|| {
            calls += 1;
            std::future::ready(Ok(json!({"documents_indexed":0,"retry_after":0})))
        })
        .await;
        assert!(result.is_err());
        assert_eq!(calls, 4);
        assert!(
            ready(|| async { Ok(json!({"documents_indexed":0,"retry_after":11})) })
                .await
                .is_err()
        );
    }
}
