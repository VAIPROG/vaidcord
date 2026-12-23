use super::*;
use axum::extract::RawQuery;

pub async fn search(
    State(room): State<Room>,
    Path(guild): Path<String>,
    RawQuery(raw): RawQuery,
) -> Result<Json<Value>, Failure> {
    if !fixtures::exists(&room, &guild) {
        return Err(error(StatusCode::NOT_FOUND, 10004, "Unknown Guild"));
    }
    let mut authors = Vec::new();
    let mut channels = Vec::new();
    let mut text = String::new();
    let mut ascending = false;
    let (mut limit, mut offset) = (25usize, 0usize);
    let (mut min, mut max) = (0u64, u64::MAX);
    for (key, value) in form_urlencoded::parse(raw.as_deref().unwrap_or_default().as_bytes()) {
        match key.as_ref() {
            "author_id" => authors.push(value.into_owned()),
            "channel_id" => channels.push(value.into_owned()),
            "content" => text = value.to_lowercase(),
            "sort_by" if value == "timestamp" => (),
            "sort_order" if value == "asc" || value == "desc" => ascending = value == "asc",
            "limit" => limit = value.parse().map_err(|_| invalid())?,
            "offset" => offset = value.parse().map_err(|_| invalid())?,
            "min_id" => min = value.parse().map_err(|_| invalid())?,
            "max_id" => max = value.parse().map_err(|_| invalid())?,
            _ => return Err(invalid()),
        }
    }
    if !(1..=25).contains(&limit) || offset > 9975 {
        return Err(invalid());
    }
    let mut hits = Vec::new();
    for bucket in room
        .messages
        .lock()
        .unwrap()
        .values()
        .filter(|c| c.info["guild_id"] == guild)
    {
        for row in bucket.history.iter() {
            let id = row["id"].as_str().unwrap().parse::<u64>().unwrap();
            if id <= min
                || id >= max
                || (!authors.is_empty() && !authors.iter().any(|x| row["author"]["id"] == *x))
                || (!channels.is_empty() && !channels.iter().any(|x| row["channel_id"] == *x))
                || !row["content"]
                    .as_str()
                    .unwrap()
                    .to_lowercase()
                    .contains(&text)
            {
                continue;
            }
            hits.push((id, row.clone()));
        }
    }
    hits.sort_unstable_by_key(|(id, _)| *id);
    if !ascending {
        hits.reverse()
    }
    let total = hits.len();
    let messages: Vec<_> = hits
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(|(_, mut msg)| {
            msg["hit"] = json!(true);
            vec![msg]
        })
        .collect();
    Ok(Json(
        json!({"messages":messages,"total_results":total,"doing_deep_historical_index":false}),
    ))
}
