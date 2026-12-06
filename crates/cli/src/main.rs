use knowledge_cli::{
    launch::{Action, Command, Launch, LaunchError, Query, bank_dir, wants_json},
    query::{Answer, QueryError, answer, stale_answer},
    tools::{Tool, definitions},
    view::{UnknownView, View, view_of},
};
use knowledge_code::{
    check::check,
    git::{GitError, changed_since, checked_commit, repository},
    stale::stale,
};
use knowledge_markdown::Bank;
use serde_json::json;
use std::{
    env,
    ffi::OsString,
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

const FAILURE_EXIT: u8 = 1;
const USAGE_EXIT: u8 = 2;
const USAGE_HINT: &str = "kb tools lists every command and its inputs";
const NOT_FOUND_HINT: &str = "find ids with kb <bank> list or kb <bank> search \"<text>\"; a folder's own node is <folder>/overview";
const VIEW_HINT: &str = "set x-view in the bank's index.md to software-concerns or principles, or leave it out for software-concerns";

/// Why a run failed: `code` and `message` for `--json`, `detail` for people.
struct Failure {
    exit: u8,
    code: &'static str,
    message: String,
    detail: String,
    hint: Option<&'static str>,
}

impl Failure {
    fn new(code: &'static str, error: impl ToString) -> Self {
        let message = error.to_string();
        Self {
            exit: FAILURE_EXIT,
            code,
            detail: message.clone(),
            message,
            hint: None,
        }
    }
}

impl From<GitError> for Failure {
    fn from(error: GitError) -> Self {
        let code = match error {
            GitError::NoRepository => "no_repository",
            GitError::NoCommit => "no_commit",
            GitError::Failed { .. } => "git_failed",
        };
        Self::new(code, error)
    }
}

impl From<LaunchError> for Failure {
    fn from(error: LaunchError) -> Self {
        match &error {
            LaunchError::Usage(message) => Self {
                exit: USAGE_EXIT,
                code: "usage",
                message: message.clone(),
                detail: error.to_string(),
                hint: Some(USAGE_HINT),
            },
            LaunchError::NoDataFolder => Self::new("no_data_folder", error),
        }
    }
}

/// How a command writes its answer: plain text or `--json`.
#[derive(Clone, Copy)]
enum AnswerFormat {
    Text,
    Json,
}

impl AnswerFormat {
    fn from_launch(launch: &Launch) -> Self {
        if launch.json { Self::Json } else { Self::Text }
    }

    fn is_json(self) -> bool {
        matches!(self, Self::Json)
    }
}

fn main() -> ExitCode {
    let arguments: Vec<OsString> = env::args_os().skip(1).collect();
    let json = wants_json(&arguments);
    match run(arguments) {
        Ok(output) => match io::stdout().write_all(output.as_bytes()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::from(FAILURE_EXIT),
        },
        Err(failure) => {
            if json {
                let error =
                    json!({"code": failure.code, "message": failure.message, "hint": failure.hint});
                eprintln!("{}", json!({ "error": error }));
            } else {
                eprintln!("kb: {}", failure.detail);
            }
            ExitCode::from(failure.exit)
        }
    }
}

fn run(arguments: Vec<OsString>) -> Result<String, Failure> {
    let launch = Launch::from_arguments(arguments)?;
    let format = AnswerFormat::from_launch(&launch);
    dispatch(launch.command, format)
}

fn dispatch(command: Command, format: AnswerFormat) -> Result<String, Failure> {
    match command {
        Command::Tools(None) => Ok(format!("{}\n", definitions())),
        Command::Tools(Some(tool)) => Ok(format!("{}\n", Tool::definition(tool))),
        Command::Bank { bank, action } => run_bank(&bank, action, format),
    }
}

fn run_bank(bank: &str, action: Action, format: AnswerFormat) -> Result<String, Failure> {
    let dir = bank_dir(bank, env::var_os("XDG_DATA_HOME"), env::var_os("HOME"))?;
    let bank = read_bank(&dir)?;
    match action {
        Action::Ask(query) => ask(&bank, &query, format),
        Action::Stale(count) => list_stale(&bank, count, format),
        Action::Render => render(&bank, &dir, format),
    }
}

fn read_bank(dir: &Path) -> Result<Bank, Failure> {
    knowledge_markdown::read(dir).map_err(|error| Failure::new("bank_unreadable", error))
}

fn ask(bank: &Bank, query: &Query, format: AnswerFormat) -> Result<String, Failure> {
    let answer = answer(bank, query).map_err(not_found)?;
    Ok(print(&answer, format.is_json()))
}

fn not_found(error: QueryError) -> Failure {
    Failure {
        hint: Some(NOT_FOUND_HINT),
        ..Failure::new("not_found", error)
    }
}

fn list_stale(bank: &Bank, count: usize, format: AnswerFormat) -> Result<String, Failure> {
    let changed = changes_since_bank_commit(bank)?;
    let found = stale_answer(stale(bank, |_| &changed), count);
    Ok(print(&found, format.is_json()))
}

fn changes_since_bank_commit(bank: &Bank) -> Result<Vec<String>, Failure> {
    let repo = repository(bank).ok_or(GitError::NoRepository)?;
    let commit = checked_commit(bank).ok_or(GitError::NoCommit)?;
    changed_since(&repo, commit).map_err(Into::into)
}

fn render(bank: &Bank, dir: &Path, format: AnswerFormat) -> Result<String, Failure> {
    warn_about_code(bank);
    let view = view_of(bank).map_err(unknown_view)?;
    let summary = rendered_summary(view, bank, dir)?;
    Ok(summary_output(summary, format))
}

fn warn_about_code(bank: &Bank) {
    check(bank)
        .iter()
        .for_each(|warning| eprintln!("{warning}"));
}

fn unknown_view(error: UnknownView) -> Failure {
    Failure {
        hint: Some(VIEW_HINT),
        ..Failure::new("unknown_view", error)
    }
}

fn rendered_summary(view: View, bank: &Bank, dir: &Path) -> Result<String, Failure> {
    match view {
        View::SoftwareConcerns => knowledge_software_concerns::render::render(bank, dir),
        View::Principles => knowledge_principles::render::render(bank, dir),
    }
    .map_err(|error| Failure::new("render_failed", error))
}

fn summary_output(summary: String, format: AnswerFormat) -> String {
    if format.is_json() {
        return format!("{}\n", json!({ "summary": summary }));
    }
    summary + "\n"
}

/// In text the note about left-out rows goes to stderr, so stdout stays one row per line.
fn print(answer: &Answer, json: bool) -> String {
    if json {
        return format!("{}\n", answer.json());
    }
    if let Answer::Rows { rows, omitted, .. } = answer
        && *omitted > 0
    {
        eprintln!(
            "kb: {omitted} more not shown; give a count of {} to see all",
            rows.len() + omitted
        );
    }
    answer.text()
}
