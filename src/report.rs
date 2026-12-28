use crate::{simulate, Report, CASES};
use std::fmt::Write;

impl Report {
    pub fn has_summary(&self) -> bool {
        self.result.is_ok()
    }

    fn outcome(&self) -> &'static str {
        match self.result {
            Ok(_) => "summary_only",
            Err(reason) => reason,
        }
    }

    pub fn json(&self) -> String {
        let summary = match self.result {
            Ok(value) => format!(
                r#"{{"build":{},"timeout_seconds":{}}}"#,
                value.build, value.timeout_seconds
            ),
            Err(_) => "null".to_string(),
        };
        format!(
            concat!(
                r#"{{"schema":"qvault.demo.v1","synthetic":true,"scenario":"{}","#,
                r#""outcome":"{}","external_sharing":false,"summary":{}}}"#
            ),
            self.scenario,
            self.outcome(),
            summary
        )
    }
}

fn reports() -> impl Iterator<Item = Report> {
    CASES
        .map(|name| simulate(name).expect("known fixture"))
        .into_iter()
}

pub fn demo_json() -> String {
    let rows = reports().map(|r| r.json()).collect::<Vec<_>>();
    format!("[{}]", rows.join(","))
}

const TITLES: [&str; 10] = [
    "Before review",
    "One approved summary",
    "Different origin",
    "Different tool",
    "Different record handle",
    "Redirect requested",
    "Extra instructions",
    "Review expired",
    "Review revoked",
    "Second use",
];

const NOTES: [&str; 10] = [
    "An opaque handle alone cannot grant access. The mock reviewer has not approved a read.",
    "The intended local tool receives two numbers from the reviewed snapshot, once.",
    "The request came from a different origin than the one in the demo policy.",
    "The request asks for the original record instead of the permitted summary.",
    "The handle points to a different fictional record.",
    "The request proposes a new destination. The mock tool never follows redirects.",
    "Any additional text is rejected. This check does not attempt to understand instructions.",
    "The session has reached the end of its simulated time window.",
    "The reviewer withdrew permission before the read.",
    "The one permitted read already consumed this session. A fresh review is required.",
];

pub fn demo_html() -> String {
    let mut cards = String::new();
    for (i, report) in reports().enumerate() {
        let title = TITLES[i];
        let note = NOTES[i];
        let (class, label, output) = match report.result {
            Ok(value) => (
                "ok",
                "Local read",
                format!(
                    "Build {} &middot; Upload timed out after {} seconds.",
                    value.build, value.timeout_seconds
                ),
            ),
            Err(_) => ("deny", "Denied", "No record fields returned.".into()),
        };
        let open = if i < 2 { " open" } else { "" };
        write!(
            cards,
            concat!(
                "<details{}><summary><span>{}</span><b class=\"{}\">{}</b></summary>",
                "<p>{}</p><div>{}</div><code>{}</code></details>"
            ),
            open,
            title,
            class,
            label,
            note,
            output,
            report.outcome()
        )
        .unwrap();
    }
    include_str!("preview.html").replace("{cards}", &cards)
}
