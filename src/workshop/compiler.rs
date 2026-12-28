//! Host-only pack compiler. No manifest text is interpreted as Rust.
use serde::Deserialize;
use std::{fmt::Write, fs, path::Path};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pack {
    api: u8,
    id: String,
    version: String,
    author: String,
    license: String,
    title: String,
    summary: String,
    limit: u16,
    steps: Vec<Step>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    place: String,
    travel: String,
    hold: u8,
}

fn valid_text(s: &str, max: usize) -> bool {
    !s.is_empty()
        && s.trim() == s
        && s.chars().count() <= max
        && s.chars()
            .all(|c| matches!(c, ' '..='~' | '一'..='鿿' | '。' | '，' | '！' | '？' | '、' | '·'))
}

fn compile_one(name: &str, bytes: &[u8]) -> Result<String, String> {
    // Serde also accepts positional arrays for structs. The public protocol
    // requires named fields, including inside each step.
    let shape: serde_json::Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if !shape.is_object()
        || shape["steps"]
            .as_array()
            .is_none_or(|v| v.iter().any(|x| !x.is_object()))
    {
        return Err("expected a pack object and an array of step objects".into());
    }
    let p: Pack = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if p.api != 1 || p.license != "MIT" {
        return Err("expected api 1 and license MIT".into());
    }
    let Some((owner, slug)) = p.id.split_once('.') else {
        return Err("expected owner.slug".into());
    };
    let token = |s: &str| {
        !s.is_empty()
            && !s.starts_with('-')
            && !s.ends_with('-')
            && !s.contains("--")
            && s.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    if !token(owner)
        || !token(slug)
        || owner.len() > 39
        || slug.len() > 32
        || !owner.eq_ignore_ascii_case(&p.author)
        || name != format!("{}.json", p.id)
    {
        return Err("filename, id and author must agree (lowercase owner.slug.json)".into());
    }
    let parts: Vec<_> = p.version.split('.').collect();
    if parts.len() != 3
        || parts.iter().any(|s| {
            s.parse::<u16>().is_err() || s.starts_with('+') || (s.len() > 1 && s.starts_with('0'))
        })
        || p.version == "0.0.0"
    {
        return Err("version must be a nonzero X.Y.Z (0..65535 per component)".into());
    }
    if !valid_text(&p.title, 12) || !valid_text(&p.summary, 22) {
        return Err(
            "invalid title (1..12) or summary (1..22), check characters and whitespace".into(),
        );
    }
    if !(1..=12).contains(&p.steps.len()) || !(p.limit == 0 || (10..=3600).contains(&p.limit)) {
        return Err("expected 1..12 steps, limit 0 or 10..3600 seconds".into());
    }
    let mut out = format!(
        "Pack{{id:{:?},version:{:?},author:{:?},title:{:?},summary:{:?},limit:{},steps:&[",
        p.id, p.version, p.author, p.title, p.summary, p.limit
    );
    let mut minimum = 0u16;
    for (i, s) in p.steps.iter().enumerate() {
        let place = match s.place.as_str() {
            "houde" => 0,
            "library" => 1,
            "boxue" => 2,
            "main" => 3,
            "xiongchu" => 4,
            "stadium" => 5,
            "zhuoyue" => 6,
            _ => return Err(format!("step {}: unknown place", i + 1)),
        };
        let travel = match s.travel.as_str() {
            "any" => "Any",
            "walk" => "Walk",
            "ride" => "Ride",
            _ => return Err(format!("step {}: expected any, walk or ride", i + 1)),
        };
        if s.hold > 30 || (i > 0 && s.place == p.steps[i - 1].place) {
            return Err(format!(
                "step {}: hold must be 0..30 and consecutive places must differ",
                i + 1
            ));
        }
        minimum += u16::from(s.hold);
        write!(
            out,
            "Step{{place:{place},travel:Travel::{travel},hold:{}}},",
            s.hold
        )
        .unwrap();
    }
    if p.limit != 0 && minimum >= p.limit {
        return Err("time limit must exceed total hold time".into());
    }
    out.push_str("]},");
    Ok(out)
}

pub fn compile(dir: &Path) -> Result<String, String> {
    let entries = fs::read_dir(dir).map_err(|e| e.to_string())?;
    let mut files = Vec::new();
    for entry in entries {
        let file = entry.map_err(|e| e.to_string())?;
        if files.len() >= 64 {
            return Err("at most 64 packs".into());
        }
        if !file.file_type().map_err(|e| e.to_string())?.is_file()
            || file.metadata().map_err(|e| e.to_string())?.len() > 8192
        {
            return Err(format!(
                "{:?}: expected a regular file of at most 8192 bytes",
                file.file_name()
            ));
        }
        files.push(file.path());
    }
    if files.is_empty() {
        return Err("at least one built-in pack required".into());
    }
    files.sort();
    let mut out = String::from("&[");
    for file in files {
        let name = file
            .file_name()
            .unwrap()
            .to_str()
            .ok_or("invalid UTF-8 filename")?;
        let row = compile_one(name, &fs::read(&file).map_err(|e| e.to_string())?)
            .map_err(|e| format!("{name}: {e}"))?;
        out.push_str(&row);
    }
    out.push(']');
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    const NAME: &str = "liunian520.campus.json";
    fn pack() -> Value {
        serde_json::from_str(include_str!("../../workshop/packs/liunian520.campus.json")).unwrap()
    }
    fn invalid(p: &Value) {
        assert!(compile_one(NAME, p.to_string().as_bytes()).is_err(), "{p}");
    }
    #[test]
    fn workshop_rejects_unknown_keys_identity_and_executable_content() {
        for (key, value) in [
            ("api", json!(2)),
            ("id", json!("../bad")),
            ("license", json!("custom")),
            ("author", json!("other")),
            ("version", json!("01.0.0")),
            ("script", json!("anything")),
            ("summary", json!("a\nb")),
            ("title", json!("")),
            ("limit", json!(9)),
        ] {
            let mut p = pack();
            p[key] = value;
            invalid(&p);
        }
        let json = pack().to_string().replacen('{', "{\"api\":1,", 1);
        assert!(compile_one(NAME, json.as_bytes()).is_err());
        assert!(compile_one("other.json", pack().to_string().as_bytes()).is_err());
    }
    #[test]
    fn workshop_rejects_ambiguous_impossible_and_unbounded_steps() {
        for bad in [
            json!([]),
            json!([["boxue", "ride", 1]]),
            json!([{"place":"outside","travel":"ride","hold":0}]),
            json!([{"place":"main","travel":"ride","hold":31}]),
            json!([{"place":"main","travel":"drive","hold":1}]),
            json!([{"place":"main","travel":"ride","hold":1,"reward":5}]),
        ] {
            let mut p = pack();
            p["steps"] = bad;
            invalid(&p);
        }
        let mut p = pack();
        p["steps"][1]["place"] = p["steps"][0]["place"].clone();
        invalid(&p);
        let mut p = pack();
        p["limit"] = json!(10);
        p["steps"][0]["hold"] = json!(10);
        invalid(&p);
    }
    #[test]
    fn workshop_catalog_is_deterministic_and_strings_are_escaped() {
        let dir = Path::new("workshop/packs");
        assert_eq!(compile(dir).unwrap(), compile(dir).unwrap());
        let mut p = pack();
        p["title"] = json!("a\"b\\c");
        assert!(
            compile_one(NAME, p.to_string().as_bytes())
                .unwrap()
                .contains("a\\\"b\\\\c")
        );
    }
}
