use serde_json::Value;

pub fn plain(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        value => value.to_string(),
    }
}

pub fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

pub fn listing(data: &Value) -> String {
    let Some(fields) = data.as_object() else {
        return lines(data).join("\n");
    };
    let mut parts: Vec<String> = Vec::new();
    let about: Vec<_> = fields
        .iter()
        .filter(|(name, _)| !matches!(name.as_str(), "items" | "next_cursor"))
        .flat_map(|(name, value)| field(name, value))
        .collect();
    if !about.is_empty() {
        parts.push(about.join("\n"));
    }
    parts.extend(
        list(&data["items"])
            .iter()
            .map(|item| lines(item).join("\n")),
    );
    if parts.is_empty() {
        return "No results.".to_owned();
    }
    parts.join("\n\n")
}

fn lines(value: &Value) -> Vec<String> {
    match value {
        Value::Null => Vec::new(),
        Value::Object(fields) => fields
            .iter()
            .flat_map(|(name, value)| field(name, value))
            .collect(),
        Value::Array(items) => items
            .iter()
            .flat_map(|item| {
                lines(item).into_iter().enumerate().map(|(at, line)| {
                    let lead = if at == 0 { "- " } else { "  " };
                    format!("{lead}{line}")
                })
            })
            .collect(),
        value => plain(value).lines().map(str::to_owned).collect(),
    }
}

fn field(name: &str, value: &Value) -> Vec<String> {
    let nested = |value: &Value| value.is_object() || value.is_array();
    if let Value::Array(items) = value
        && !items.is_empty()
        && !items.iter().any(nested)
    {
        let items: Vec<_> = items.iter().map(plain).collect();
        return vec![format!("{name}: {}", items.join(", "))];
    }
    let below = lines(value);
    match below.as_slice() {
        [] => Vec::new(),
        [only] if !nested(value) => vec![format!("{name}: {only}")],
        _ => std::iter::once(format!("{name}:"))
            .chain(below.iter().map(|line| format!("  {line}")))
            .collect(),
    }
}

pub fn page(data: &Value) -> String {
    let mut parts = Vec::new();
    for (name, value) in data.as_object().into_iter().flatten() {
        let text = match name.as_str() {
            "metadata" | "url" | "index" | "screenshot" | "actions" => continue,
            "links" if value.is_object() => [&value["internal"], &value["external"]]
                .map(links)
                .join("\n"),
            "links" | "images" => links(value),
            "pages" => list(value)
                .iter()
                .map(|page| format!("## Page {}\n\n{}", page["number"], plain(&page["markdown"])))
                .collect::<Vec<_>>()
                .join("\n\n"),
            _ if value.is_string() => plain(value),
            _ => format!("{value:#}"),
        };
        parts.push((name, text));
    }
    if let [(_, only)] = parts.as_slice() {
        return only.clone();
    }
    parts
        .iter()
        .map(|(name, text)| match name.as_str() {
            "markdown" => text.clone(),
            name => format!("## {name}\n\n{text}"),
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

pub fn links(value: &Value) -> String {
    list(value)
        .iter()
        .map(|link| {
            let label = ["title", "text", "alt"]
                .iter()
                .find_map(|name| link[name].as_str())
                .map(|label| label.split_whitespace().collect::<Vec<_>>().join(" "))
                .unwrap_or_default();
            format!("{}  {label}", plain(&link["url"]))
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn part(text: &str, start: usize, most: usize) -> &str {
    let from = text
        .char_indices()
        .nth(start)
        .map_or(text.len(), |(at, _)| at);
    let rest = &text[from..];
    let Some((end, _)) = rest.char_indices().nth(most) else {
        return rest;
    };
    let word = rest[..end]
        .rfind(char::is_whitespace)
        .filter(|at| *at > 0)
        .unwrap_or(end);
    &rest[..word]
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{listing, part};

    #[test]
    fn site_data_reads_as_plain_lines() {
        let data = json!({
            "total": 2,
            "items": [
                {"title": "One", "tags": ["a", "b"], "author": {"name": "Ann"}, "text": "x\ny"},
                {"title": "Two", "replies": [{"by": "Bo", "text": "hi"}], "empty": []},
            ],
            "next_cursor": "abc",
        });
        let text = "total: 2\n\ntitle: One\ntags: a, b\nauthor:\n  name: Ann\ntext:\n  x\n  y\n\n\
                    title: Two\nreplies:\n  - by: Bo\n    text: hi";
        assert_eq!(listing(&data), text);
        assert_eq!(listing(&json!({"items": []})), "No results.");
    }

    #[test]
    fn parts_end_between_words_and_join_into_the_whole_text() {
        assert_eq!(part("één twee drie", 0, 9), "één twee");
        assert_eq!(part("één twee drie", 8, 9), " drie");
        assert_eq!(part("a verylongword", 1, 5), " very");
        assert_eq!(part("short", 0, 9), "short");
    }
}
