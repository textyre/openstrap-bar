use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{BufRead, BufReader},
    process::{Command, Stdio},
    thread,
};
use tauri::{AppHandle, Emitter};

const WORKSPACES_CHANGED_EVENT: &str = "workspaces-changed";
const ALWAYS_VISIBLE_WORKSPACES: i32 = 3;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Workspace {
    number: i32,
    name: String,
    active: bool,
    occupied: bool,
    icons: Vec<String>,
}

#[derive(Deserialize)]
struct I3Workspace {
    num: i32,
    name: String,
    focused: bool,
}

#[derive(Deserialize)]
struct I3TreeNode {
    #[serde(rename = "type")]
    kind: Option<String>,
    num: Option<i32>,
    window: Option<u64>,
    app_id: Option<String>,
    window_properties: Option<I3WindowProperties>,
    #[serde(default)]
    nodes: Vec<I3TreeNode>,
    #[serde(default)]
    floating_nodes: Vec<I3TreeNode>,
}

#[derive(Deserialize)]
struct I3WindowProperties {
    class: Option<String>,
    instance: Option<String>,
}

#[derive(Deserialize)]
struct I3Event {
    change: String,
}

#[tauri::command]
pub fn get_workspaces() -> Result<Vec<Workspace>, String> {
    read_workspaces()
}

#[tauri::command]
pub fn switch_workspace(number: i32) -> Result<(), String> {
    if number < 1 {
        return Err("workspace number must be positive".to_string());
    }

    run_i3(&[&workspace_command(number)]).map(|_| ())
}

fn read_workspaces() -> Result<Vec<Workspace>, String> {
    let workspaces = run_i3(&["-t", "get_workspaces"])?;
    let tree = run_i3(&["-t", "get_tree"])?;
    parse_workspaces(&workspaces, &tree)
}

fn run_i3(args: &[&str]) -> Result<String, String> {
    let output = Command::new("i3-msg")
        .args(args)
        .output()
        .map_err(|error| format!("could not run i3-msg: {error}"))?;

    if !output.status.success() {
        return Err(format!(
            "i3-msg failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub fn start_monitor(app: AppHandle) {
    thread::spawn(move || {
        if let Err(error) = monitor(app) {
            eprintln!("[openstrap-bar][workspace] monitor stopped: {error}");
        }
    });
}

fn monitor(app: AppHandle) -> Result<(), String> {
    let mut child = Command::new("i3-msg")
        .args(["-t", "subscribe", "-m", r#"["workspace","window"]"#])
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("could not subscribe through i3-msg: {error}"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "i3-msg subscription has no stdout".to_string())?;

    for line in BufReader::new(stdout).lines() {
        let line = line.map_err(|error| format!("could not read i3 event: {error}"))?;
        let Ok(event) = serde_json::from_str::<I3Event>(&line) else {
            continue;
        };
        let workspaces = read_workspaces()
            .map_err(|error| format!("could not refresh after {} event: {error}", event.change))?;

        app.emit(WORKSPACES_CHANGED_EVENT, workspaces)
            .map_err(|error| format!("could not emit workspace list: {error}"))?;
    }

    let status = child
        .wait()
        .map_err(|error| format!("could not wait for i3-msg: {error}"))?;
    Err(format!("i3-msg subscription exited with {status}"))
}

fn parse_workspaces(workspaces_json: &str, tree_json: &str) -> Result<Vec<Workspace>, String> {
    let actual = serde_json::from_str::<Vec<I3Workspace>>(workspaces_json)
        .map_err(|error| format!("invalid i3 workspace response: {error}"))?
        .into_iter()
        .filter(|workspace| workspace.num > 0)
        .map(|workspace| (workspace.num, workspace))
        .collect::<BTreeMap<_, _>>();
    let tree = serde_json::from_str::<I3TreeNode>(tree_json)
        .map_err(|error| format!("invalid i3 tree response: {error}"))?;
    let mut occupied = BTreeSet::new();
    collect_occupied_workspaces(&tree, &mut occupied);
    let mut icons_by_workspace = BTreeMap::new();
    collect_workspace_icons(&tree, &mut icons_by_workspace);

    let later = actual
        .iter()
        .filter(|(number, workspace)| {
            **number > ALWAYS_VISIBLE_WORKSPACES && (workspace.focused || occupied.contains(number))
        })
        .map(|(number, _)| *number);

    Ok((1..=ALWAYS_VISIBLE_WORKSPACES)
        .chain(later)
        .map(|number| {
            let workspace = actual.get(&number);
            Workspace {
                number,
                name: workspace
                    .map(|workspace| workspace.name.clone())
                    .unwrap_or_else(|| number.to_string()),
                active: workspace.is_some_and(|workspace| workspace.focused),
                occupied: occupied.contains(&number),
                icons: icons_by_workspace.get(&number).cloned().unwrap_or_default(),
            }
        })
        .collect())
}

fn collect_workspace_icons(node: &I3TreeNode, icons_by_workspace: &mut BTreeMap<i32, Vec<String>>) {
    if node.kind.as_deref() == Some("workspace") {
        if let Some(number) = node.num.filter(|number| *number > 0) {
            let mut icons = Vec::new();
            collect_application_icons(node, &mut icons);
            icons_by_workspace.insert(number, icons);
        }
        return;
    }

    for child in node.nodes.iter().chain(&node.floating_nodes) {
        collect_workspace_icons(child, icons_by_workspace);
    }
}

fn collect_application_icons(node: &I3TreeNode, icons: &mut Vec<String>) {
    if node.window.is_some() {
        let icon = application_icon(node);
        if !icons.iter().any(|existing| existing == icon) {
            icons.push(icon.to_string());
        }
    }

    for child in node.nodes.iter().chain(&node.floating_nodes) {
        collect_application_icons(child, icons);
    }
}

fn application_icon(node: &I3TreeNode) -> &'static str {
    let class = node
        .window_properties
        .as_ref()
        .and_then(|properties| properties.class.as_deref())
        .unwrap_or_default();
    let instance = node
        .window_properties
        .as_ref()
        .and_then(|properties| properties.instance.as_deref())
        .unwrap_or_default();
    let identity = format!(
        "{} {} {}",
        class,
        instance,
        node.app_id.as_deref().unwrap_or_default()
    )
    .to_lowercase();

    if identity.contains("firefox") {
        "\u{f269}"
    } else if ["chromium", "google-chrome", "brave"]
        .iter()
        .any(|name| identity.contains(name))
    {
        "\u{f268}"
    } else if [
        "alacritty",
        "kitty",
        "foot",
        "wezterm",
        "xterm",
        "urxvt",
        "konsole",
    ]
    .iter()
    .any(|name| identity.contains(name))
    {
        "\u{f120}"
    } else if ["code-oss", "vscodium", "visual studio code"]
        .iter()
        .any(|name| identity.contains(name))
    {
        "\u{f121}"
    } else if ["thunar", "nautilus", "dolphin", "pcmanfm"]
        .iter()
        .any(|name| identity.contains(name))
    {
        "\u{f07b}"
    } else if identity.contains("telegram") {
        "\u{f2c6}"
    } else if identity.contains("spotify") {
        "\u{f1bc}"
    } else if identity.contains("steam") {
        "\u{f1b6}"
    } else {
        "\u{f2d0}"
    }
}

fn collect_occupied_workspaces(node: &I3TreeNode, occupied: &mut BTreeSet<i32>) {
    if node.kind.as_deref() == Some("workspace") {
        if let Some(number) = node.num {
            if number > 0 && contains_window(node) {
                occupied.insert(number);
            }
        }
        return;
    }

    for child in node.nodes.iter().chain(&node.floating_nodes) {
        collect_occupied_workspaces(child, occupied);
    }
}

fn contains_window(node: &I3TreeNode) -> bool {
    node.window.is_some()
        || node
            .nodes
            .iter()
            .chain(&node.floating_nodes)
            .any(contains_window)
}

fn workspace_command(number: i32) -> String {
    format!("workspace number {number}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn keeps_first_three_and_only_active_or_occupied_later_workspaces() {
        let workspaces = parse_workspaces(
            r#"[
                {"num": 1, "name": "1:web", "focused": false},
                {"num": 4, "name": "4:code", "focused": false},
                {"num": 5, "name": "5:float", "focused": false},
                {"num": 6, "name": "6:active", "focused": true},
                {"num": 7, "name": "7:empty", "focused": false}
            ]"#,
            r#"{
                "type": "root",
                "nodes": [{
                    "type": "output",
                    "nodes": [
                        {
                            "type": "workspace",
                            "num": 1,
                            "nodes": []
                        },
                        {
                            "type": "workspace",
                            "num": 4,
                            "nodes": [{
                                "type": "con",
                                "nodes": [{
                                    "type": "con",
                                    "window": 4100,
                                    "window_properties": {
                                        "class": "Firefox",
                                        "instance": "Navigator"
                                    }
                                }]
                            }]
                        },
                        {
                            "type": "workspace",
                            "num": 5,
                            "floating_nodes": [{
                                "type": "floating_con",
                                "nodes": [{
                                    "type": "con",
                                    "window": 5100,
                                    "window_properties": {
                                        "class": "Alacritty",
                                        "instance": "Alacritty"
                                    }
                                }]
                            }]
                        },
                        {
                            "type": "workspace",
                            "num": 6,
                            "nodes": []
                        },
                        {
                            "type": "workspace",
                            "num": 7,
                            "nodes": []
                        }
                    ]
                }]
            }"#,
        )
        .unwrap();

        assert_eq!(
            serde_json::to_value(workspaces).unwrap(),
            json!([
                {"number": 1, "name": "1:web", "active": false, "occupied": false, "icons": []},
                {"number": 2, "name": "2", "active": false, "occupied": false, "icons": []},
                {"number": 3, "name": "3", "active": false, "occupied": false, "icons": []},
                {"number": 4, "name": "4:code", "active": false, "occupied": true, "icons": ["\u{f269}"]},
                {"number": 5, "name": "5:float", "active": false, "occupied": true, "icons": ["\u{f120}"]},
                {"number": 6, "name": "6:active", "active": true, "occupied": false, "icons": []}
            ])
        );
    }

    #[test]
    fn maps_window_classes_to_stable_icons_and_deduplicates_them() {
        let tree = serde_json::from_value::<I3TreeNode>(json!({
            "type": "workspace",
            "num": 1,
            "nodes": [
                {
                    "type": "con",
                    "window": 1,
                    "window_properties": {"class": "Firefox"}
                },
                {
                    "type": "con",
                    "window": 2,
                    "window_properties": {"class": "firefox"}
                },
                {
                    "type": "con",
                    "window": 3,
                    "window_properties": {"class": "Alacritty"}
                },
                {
                    "type": "con",
                    "window": 4,
                    "window_properties": {"class": "unknown-app"}
                }
            ]
        }))
        .unwrap();
        let mut icons = Vec::new();

        collect_application_icons(&tree, &mut icons);

        assert_eq!(icons, vec!["\u{f269}", "\u{f120}", "\u{f2d0}"]);
    }

    #[test]
    fn builds_a_safe_numeric_switch_command() {
        assert_eq!(workspace_command(12), "workspace number 12");
    }
}
