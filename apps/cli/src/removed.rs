use std::ffi::OsString;

pub fn advice(args: &[OsString]) -> Option<String> {
    let command = args
        .iter()
        .skip(1)
        .find(|arg| !arg.to_string_lossy().starts_with('-'))?
        .to_str()?;
    let instead = match command {
        "extract" => "Use `stophy scrape <url> --schema <json>` to pull out fields.",
        "agent" => "Use `stophy search <words> --read` and let your own agent do the thinking.",
        "batch" => "Run `stophy scrape <url>` for each page, or `stophy crawl <url>` for a site.",
        "parsers" | "endpoints" | "describe" => {
            "Use `stophy tool <site>` to find a site tool and its options."
        }
        "webhook" | "webhooks" => {
            "Use `stophy monitor create <url> --every 1d --webhook <url>`, or send webhook in --options to crawl."
        }
        "logs" | "activity" => {
            "See your calls at https://stophy.dev/dashboard, or run `stophy usage`."
        }
        "doctor" | "whoami" => "Use `stophy status`.",
        "signup" => "Use `stophy login`.",
        "version" => "Use `stophy --version`.",
        "update" | "upgrade" => {
            "Run `npm install -g @stophy/cli@latest`, or the installer from https://stophy.dev/install again."
        }
        _ => return None,
    };
    Some(format!("There is no `stophy {command}`. {instead}"))
}
