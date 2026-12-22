//! The HTML page for --report. One file, no scripts, nothing loaded from outside.

use crate::result::{CheckResult, LIMITS};

const STYLE: &str = "
:root { color-scheme: light dark; --bg: #f6f7f9; --card: #fff; --text: #1c2430;
  --soft: #5d6878; --line: #e3e7ee; --good: #146c43; --bad: #b42318; }
@media (prefers-color-scheme: dark) {
  :root { --bg: #11151b; --card: #1a2029; --text: #e7ebf1; --soft: #9aa6b8;
    --line: #2b3441; --good: #5fd39a; --bad: #ff8a80; } }
* { box-sizing: border-box; }
body { margin: 0; padding: 24px 12px; background: var(--bg); color: var(--text);
  font: 15px/1.5 system-ui, sans-serif; }
main { max-width: 760px; margin: auto; }
h1 { margin: 0 0 4px; font-size: 24px; }
p { margin: 4px 0; color: var(--soft); overflow-wrap: anywhere; }
.card { background: var(--card); border: 1px solid var(--line); border-radius: 10px;
  padding: 16px; margin-top: 16px; }
.summary { font-weight: 600; border-left: 5px solid; }
.scroll { overflow-x: auto; }
table { width: 100%; border-collapse: collapse; }
th, td { text-align: left; padding: 8px; border-bottom: 1px solid var(--line); }
th { color: var(--soft); font-size: 12px; text-transform: uppercase; }
.number { text-align: right; }
code { font-family: ui-monospace, Consolas, monospace; }
.good { color: var(--good); }
.bad { color: var(--bad); }
ul { margin: 0; padding-left: 20px; color: var(--soft); }
";

/// Makes text safe to put inside HTML.
fn escape(text: &str) -> String {
    // '&' must be first, or we would escape our own output again.
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn table_rows(result: &CheckResult) -> String {
    let mut html = String::new();
    for row in &result.rows {
        let (class, word) = if row.present {
            ("good", "yes")
        } else {
            ("bad", "NO")
        };
        html += &format!(
            "<tr><td>{}</td><td class=\"number\">{}</td><td><code>{:#x}</code></td>\
             <td class=\"{class}\">{word}</td></tr>\n",
            escape(row.name),
            row.count,
            row.first_address,
        );
    }
    html
}

pub fn html_page(result: &CheckResult) -> String {
    let class = if result.missing().is_empty() {
        "good"
    } else {
        "bad"
    };
    let limits: String = LIMITS
        .iter()
        .map(|limit| format!("<li>{}</li>\n", escape(limit)))
        .collect();

    format!(
        "<!doctype html>
<html lang=\"en\">
<head>
<meta charset=\"utf-8\">
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">
<title>cpucheck report</title>
<style>{STYLE}</style>
</head>
<body>
<main>
<h1>cpucheck report</h1>
<p>File: <code>{file}</code></p>
<p>CPU: {cpu}</p>
<div class=\"card summary {class}\">{summary}</div>
<div class=\"card scroll\">
<table>
<tr><th>Feature</th><th class=\"number\">Instructions</th><th>First address</th><th>Present</th></tr>
{rows}</table>
</div>
<div class=\"card\">
<ul>
{limits}</ul>
</div>
</main>
</body>
</html>
",
        file = escape(&result.file),
        cpu = escape(&result.cpu),
        summary = escape(&result.summary()),
        rows = table_rows(result),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_the_file_name() {
        let result = CheckResult {
            file: "<script>\"a\"&'b'".to_string(),
            cpu: "this machine".to_string(),
            rows: Vec::new(),
        };
        let page = html_page(&result);
        assert!(!page.contains("<script>"));
        assert!(page.contains("&lt;script&gt;&quot;a&quot;&amp;&#39;b&#39;"));
    }
}
