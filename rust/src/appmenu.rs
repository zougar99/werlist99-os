use anyhow::Result;
use serde_json::Value;
use std::process::{Command, Stdio};

pub fn run(_args: &[String]) -> Result<i32> {
    let app = from_lswt()
        .or_else(from_swaymsg)
        .or_else(from_xdotool)
        .unwrap_or_default();
    let app = app
        .split_once(" -")
        .map(|(name, _)| name)
        .unwrap_or(&app)
        .trim();
    let app = if app.is_empty() { "Werlist99" } else { app };
    let escaped = serde_json::to_string(app)?;
    println!("{{\"text\":\"\",\"tooltip\":{escaped}}}");
    Ok(0)
}

fn from_lswt() -> Option<String> {
    if !crate::util::command_exists("lswt") {
        return None;
    }
    let output = Command::new("lswt")
        .arg("-j")
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let value: Value = serde_json::from_slice(&output.stdout).ok()?;
    value
        .get("toplevels")?
        .as_array()?
        .iter()
        .find_map(|toplevel| string_value(toplevel.get("app_id")))
}

fn from_swaymsg() -> Option<String> {
    if !crate::util::command_exists("swaymsg") {
        return None;
    }
    let output = Command::new("swaymsg")
        .args(["-t", "get_tree"])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let value: Value = serde_json::from_slice(&output.stdout).ok()?;
    walk_focused(&value)
}

fn walk_focused(node: &Value) -> Option<String> {
    if node
        .get("focused")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        if let Some(name) =
            string_value(node.get("app_name")).or_else(|| string_value(node.get("name")))
        {
            return Some(name);
        }
        return None;
    }
    for field in ["nodes", "floating_nodes"] {
        if let Some(children) = node.get(field).and_then(Value::as_array) {
            for child in children {
                if let Some(name) = walk_focused(child) {
                    return Some(name);
                }
            }
        }
    }
    None
}

fn from_xdotool() -> Option<String> {
    if !crate::util::command_exists("xdotool") {
        return None;
    }
    let output = Command::new("xdotool")
        .args(["getactivewindow", "getwindowname"])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let name = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (!name.is_empty()).then_some(name)
}

fn string_value(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn focused_window_searches_nested_tree_nodes() {
        let tree = json!({
            "focused": false,
            "nodes": [{
                "focused": false,
                "floating_nodes": [{"focused": true, "app_name": "Editor"}]
            }]
        });
        assert_eq!(walk_focused(&tree).as_deref(), Some("Editor"));
    }

    #[test]
    fn appmenu_json_escapes_window_names() {
        let name = "Writer \"Pro\"";
        let encoded = serde_json::to_string(name).unwrap();
        let decoded: String = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, name);
    }
}
