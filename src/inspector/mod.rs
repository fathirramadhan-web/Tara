use crate::error::{TaraError, TaraResult};
use crate::models::{LocatorCandidate, LocatorStrategy};
use regex::Regex;
use roxmltree::{Document, Node};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bounds {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Bounds {
    pub fn width(&self) -> i32 {
        (self.right - self.left).max(0)
    }

    pub fn height(&self) -> i32 {
        (self.bottom - self.top).max(0)
    }

    pub fn center(&self) -> (i32, i32) {
        ((self.left + self.right) / 2, (self.top + self.bottom) / 2)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiNode {
    pub node_id: String,
    pub tag: String,
    pub class_name: String,
    pub package_name: String,
    pub text: String,
    pub resource_id: String,
    pub content_desc: String,
    pub clickable: bool,
    pub enabled: bool,
    pub scrollable: bool,
    pub bounds: Option<Bounds>,
    pub xpath: String,
    pub candidates: Vec<LocatorCandidate>,
    pub attributes: BTreeMap<String, String>,
    pub children: Vec<UiNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InspectorSnapshot {
    pub screen_width: i32,
    pub screen_height: i32,
    pub total_nodes: usize,
    pub root: UiNode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchedNodeSummary {
    pub node_id: String,
    pub class_name: String,
    pub text: String,
    pub resource_id: String,
    pub content_desc: String,
    pub bounds: Option<Bounds>,
    pub xpath: String,
}

pub fn parse_bounds(raw: &str) -> Option<Bounds> {
    let re = Regex::new(r"^\[(-?\d+),(-?\d+)\]\[(-?\d+),(-?\d+)\]$").ok()?;
    let caps = re.captures(raw.trim())?;
    let left = caps.get(1)?.as_str().parse().ok()?;
    let top = caps.get(2)?.as_str().parse().ok()?;
    let right = caps.get(3)?.as_str().parse().ok()?;
    let bottom = caps.get(4)?.as_str().parse().ok()?;
    Some(Bounds {
        left,
        top,
        right,
        bottom,
    })
}

pub fn parse_ui_source(source: &str) -> TaraResult<InspectorSnapshot> {
    let trimmed = source.trim();
    if trimmed.is_empty() {
        return Err(TaraError::Validation("Empty page source".into()));
    }
    let doc = Document::parse(trimmed)
        .map_err(|e| TaraError::Serialization(format!("Invalid XML/DOM page source: {e}")))?;

    let root_elem = doc.root_element();
    let mut counter = 0usize;
    let root = build_node(root_elem, "", &mut counter);

    let (screen_width, screen_height) = find_max_bounds(&root).unwrap_or((1080, 1920));

    Ok(InspectorSnapshot {
        screen_width,
        screen_height,
        total_nodes: counter,
        root,
    })
}

fn find_max_bounds(node: &UiNode) -> Option<(i32, i32)> {
    let mut max_w = node.bounds.as_ref().map(|b| b.right).unwrap_or(0);
    let mut max_h = node.bounds.as_ref().map(|b| b.bottom).unwrap_or(0);
    for child in &node.children {
        if let Some((cw, ch)) = find_max_bounds(child) {
            max_w = max_w.max(cw);
            max_h = max_h.max(ch);
        }
    }
    if max_w > 0 && max_h > 0 {
        Some((max_w, max_h))
    } else {
        None
    }
}

fn build_node(node: Node<'_, '_>, parent_xpath: &str, counter: &mut usize) -> UiNode {
    *counter += 1;
    let node_id = format!("n{}", *counter);
    let tag = node.tag_name().name().to_string();

    let mut attributes = BTreeMap::new();
    for attr in node.attributes() {
        attributes.insert(attr.name().to_string(), attr.value().to_string());
    }

    let class_name = attributes
        .get("class")
        .cloned()
        .unwrap_or_else(|| tag.clone());
    let package_name = attributes.get("package").cloned().unwrap_or_default();
    let text = attributes
        .get("text")
        .cloned()
        .unwrap_or_else(|| node.text().map(|t| t.trim().to_string()).unwrap_or_default());
    let resource_id = attributes
        .get("resource-id")
        .or_else(|| attributes.get("id"))
        .cloned()
        .unwrap_or_default();
    let content_desc = attributes
        .get("content-desc")
        .or_else(|| attributes.get("aria-label"))
        .cloned()
        .unwrap_or_default();
    let clickable = attributes.get("clickable").is_some_and(|v| v == "true")
        || tag == "button"
        || tag == "a"
        || tag == "input";
    let enabled = attributes.get("enabled").is_none_or(|v| v == "true");
    let scrollable = attributes.get("scrollable").is_some_and(|v| v == "true");

    let bounds = attributes
        .get("bounds")
        .or_else(|| attributes.get("data-bounds"))
        .and_then(|b| parse_bounds(b));

    let same_tag_index = node
        .prev_siblings()
        .filter(|s| s.id() != node.id() && s.is_element() && s.tag_name().name() == tag)
        .count()
        + 1;
    let xpath = if parent_xpath.is_empty() {
        format!("/{tag}[{same_tag_index}]")
    } else {
        format!("{parent_xpath}/{tag}[{same_tag_index}]")
    };

    let mut ui_node = UiNode {
        node_id,
        tag,
        class_name,
        package_name,
        text,
        resource_id,
        content_desc,
        clickable,
        enabled,
        scrollable,
        bounds,
        xpath,
        candidates: vec![],
        attributes,
        children: vec![],
    };

    ui_node.candidates = generate_locator_candidates(&ui_node);

    for child in node.children().filter(|c| c.is_element()) {
        ui_node
            .children
            .push(build_node(child, &ui_node.xpath, counter));
    }

    ui_node
}

pub fn generate_locator_candidates(node: &UiNode) -> Vec<LocatorCandidate> {
    let mut out = Vec::new();

    if !node.content_desc.trim().is_empty() {
        out.push(LocatorCandidate {
            strategy: LocatorStrategy::AccessibilityId,
            selector: node.content_desc.clone(),
            score: 98,
            reason: "Stable cross-build Accessibility ID (content-desc)".into(),
        });
    }

    if !node.resource_id.trim().is_empty() {
        out.push(LocatorCandidate {
            strategy: LocatorStrategy::Id,
            selector: node.resource_id.clone(),
            score: 94,
            reason: "Unique Android resource-id".into(),
        });
    }

    if !node.text.trim().is_empty() {
        let escaped = node.text.replace('"', "\\\"");
        out.push(LocatorCandidate {
            strategy: LocatorStrategy::AndroidUiautomator,
            selector: format!("new UiSelector().text(\"{escaped}\")"),
            score: 84,
            reason: "Native UiSelector exact text match".into(),
        });
    }

    if let Some(css_class) = node.attributes.get("class")
        && !css_class.contains('.')
        && !css_class.trim().is_empty()
    {
        let first_cls = css_class.split_whitespace().next().unwrap_or("");
        if !first_cls.is_empty() {
            out.push(LocatorCandidate {
                strategy: LocatorStrategy::CssSelector,
                selector: format!("{}.{}", node.tag, first_cls),
                score: 90,
                reason: "WebView CSS class selector".into(),
            });
        }
    }

    if !node.resource_id.trim().is_empty() {
        out.push(LocatorCandidate {
            strategy: LocatorStrategy::Xpath,
            selector: format!(
                "//{}[@resource-id='{}']",
                node.tag, node.resource_id
            ),
            score: 76,
            reason: "Attribute-anchored XPath".into(),
        });
    } else if !node.text.trim().is_empty() {
        out.push(LocatorCandidate {
            strategy: LocatorStrategy::Xpath,
            selector: format!("//{}[@text='{}']", node.tag, node.text),
            score: 68,
            reason: "Text-anchored XPath".into(),
        });
    }

    out.push(LocatorCandidate {
        strategy: LocatorStrategy::Xpath,
        selector: node.xpath.clone(),
        score: 40,
        reason: "Absolute positional XPath (fallback)".into(),
    });

    out.sort_by(|a, b| b.score.cmp(&a.score));
    out
}

pub fn match_nodes(
    root: &UiNode,
    strategy: &LocatorStrategy,
    selector: &str,
) -> Vec<MatchedNodeSummary> {
    let mut matches = Vec::new();
    collect_matches(root, strategy, selector, &mut matches);
    matches
}

fn collect_matches(
    node: &UiNode,
    strategy: &LocatorStrategy,
    selector: &str,
    out: &mut Vec<MatchedNodeSummary>,
) {
    let matched = match strategy {
        LocatorStrategy::AccessibilityId => node.content_desc == selector,
        LocatorStrategy::Id => {
            node.resource_id == selector
                || node.resource_id.ends_with(&format!(":id/{selector}"))
        }
        LocatorStrategy::ClassName => node.class_name == selector,
        LocatorStrategy::Xpath => {
            if node.xpath == selector {
                true
            } else if selector.contains("@resource-id=") {
                extract_attr(selector, "resource-id").is_some_and(|v| node.resource_id == v)
            } else if selector.contains("@content-desc=") {
                extract_attr(selector, "content-desc").is_some_and(|v| node.content_desc == v)
            } else if selector.contains("contains(@content-desc,") {
                extract_contains(selector, "@content-desc")
                    .is_some_and(|v| node.content_desc.contains(&v))
            } else if selector.contains("@text=") {
                extract_attr(selector, "text").is_some_and(|v| node.text == v)
            } else if selector.contains("contains(@text,") {
                extract_contains(selector, "@text").is_some_and(|v| node.text.contains(&v))
            } else {
                false
            }
        }
        LocatorStrategy::AndroidUiautomator => {
            if let Some(t) = extract_fn_arg(selector, "text(") {
                node.text == t
            } else if let Some(t) = extract_fn_arg(selector, "textContains(") {
                node.text.contains(&t)
            } else if let Some(d) = extract_fn_arg(selector, "description(") {
                node.content_desc == d
            } else if let Some(d) = extract_fn_arg(selector, "descriptionContains(") {
                node.content_desc.contains(&d)
            } else if let Some(r) = extract_fn_arg(selector, "resourceId(") {
                node.resource_id == r
            } else {
                false
            }
        }
        LocatorStrategy::CssSelector => {
            if let Some(cls) = selector.strip_prefix('.') {
                node.attributes
                    .get("class")
                    .is_some_and(|c| c.split_whitespace().any(|part| part == cls))
            } else if let Some(id_val) = selector.strip_prefix('#') {
                node.resource_id == id_val
            } else if let Some((tag, cls)) = selector.split_once('.') {
                node.tag == tag
                    && node
                        .attributes
                        .get("class")
                        .is_some_and(|c| c.split_whitespace().any(|part| part == cls))
            } else {
                node.tag == selector
            }
        }
        LocatorStrategy::RepoRef => false,
    };

    if matched {
        out.push(MatchedNodeSummary {
            node_id: node.node_id.clone(),
            class_name: node.class_name.clone(),
            text: node.text.clone(),
            resource_id: node.resource_id.clone(),
            content_desc: node.content_desc.clone(),
            bounds: node.bounds.clone(),
            xpath: node.xpath.clone(),
        });
    }

    for child in &node.children {
        collect_matches(child, strategy, selector, out);
    }
}

fn extract_attr(xpath: &str, attr: &str) -> Option<String> {
    let needle = format!("@{attr}=");
    let idx = xpath.find(&needle)?;
    let rest = xpath[idx + needle.len()..].trim_start();
    let quote = rest.chars().next()?;
    let after = &rest[1..];
    let end = after.find(quote)?;
    Some(after[..end].to_string())
}

fn extract_contains(xpath: &str, attr_ref: &str) -> Option<String> {
    let needle = format!("contains({attr_ref},");
    let idx = xpath.find(&needle)?;
    let rest = xpath[idx + needle.len()..].trim_start();
    let quote = rest.chars().next()?;
    let after = &rest[1..];
    let end = after.find(quote)?;
    Some(after[..end].to_string())
}

fn extract_fn_arg(s: &str, prefix: &str) -> Option<String> {
    let idx = s.find(prefix)?;
    let rest = &s[idx + prefix.len()..];
    let quote = rest.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let after = &rest[1..];
    let end = after.find(quote)?;
    Some(after[..end].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_android_xml_generates_ranked_candidates_and_matches_locators() {
        let xml = r#"<?xml version='1.0' encoding='UTF-8' ?>
        <hierarchy rotation="0">
          <android.widget.FrameLayout index="0" class="android.widget.FrameLayout" bounds="[0,0][1080,1920]">
            <android.widget.Button index="0" class="android.widget.Button" text="Sign In" resource-id="com.tara.shopdemo:id/btn_signin" content-desc="Sign In Button" clickable="true" bounds="[90,940][990,1080]" />
          </android.widget.FrameLayout>
        </hierarchy>"#;

        let snap = parse_ui_source(xml).unwrap();
        assert_eq!(snap.screen_width, 1080);
        assert_eq!(snap.screen_height, 1920);
        assert_eq!(snap.total_nodes, 3);

        let btn = &snap.root.children[0].children[0];
        assert_eq!(
            btn.xpath,
            "/hierarchy[1]/android.widget.FrameLayout[1]/android.widget.Button[1]"
        );
        assert_eq!(btn.candidates[0].strategy, LocatorStrategy::AccessibilityId);
        assert_eq!(btn.candidates[0].selector, "Sign In Button");

        let by_id = match_nodes(
            &snap.root,
            &LocatorStrategy::Id,
            "com.tara.shopdemo:id/btn_signin",
        );
        assert_eq!(by_id.len(), 1);
        assert_eq!(by_id[0].text, "Sign In");

        let by_ui = match_nodes(
            &snap.root,
            &LocatorStrategy::AndroidUiautomator,
            "new UiSelector().text(\"Sign In\")",
        );
        assert_eq!(by_ui.len(), 1);
    }
}
