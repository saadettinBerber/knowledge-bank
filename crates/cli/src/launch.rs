use crate::tools::{DEFAULT_LIST, DEFAULT_SEARCH, DEFAULT_STALE, DEFAULT_TOP, TOOLS, Tool, tool};
use std::{error::Error, ffi::OsString, fmt, path::PathBuf};

const BANKS_FOLDER: &str = "knowledge-bank";
const JSON_FLAG: &str = "--json";

/// One line per command, from the tool table.
pub fn usage() -> String {
    let lines: Vec<String> = TOOLS
        .iter()
        .map(|tool| format!("kb <bank> {}", tool.signature()))
        .collect();
    format!(
        "Usage: {}\n       kb tools [command]\nAdd {JSON_FLAG} for JSON output.",
        lines.join("\n       ")
    )
}

#[derive(Debug, PartialEq)]
pub enum LaunchError {
    Usage(String),
    NoDataFolder,
}

impl fmt::Display for LaunchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) => write!(formatter, "{message}\n{}", usage()),
            Self::NoDataFolder => formatter.write_str("neither XDG_DATA_HOME nor HOME is set"),
        }
    }
}

impl Error for LaunchError {}

/// One question to the bank, matching one core query.
#[derive(Debug, PartialEq)]
pub enum Query {
    Show(String),
    ShowFull(String),
    DependsOn(String),
    Dependents(String),
    Children(String),
    Missing,
    List(usize),
    Top(usize),
    Search(String, usize),
}

/// Ask the graph a question, or write the bank's HTML pages.
#[derive(Debug, PartialEq)]
pub enum Action {
    Ask(Query),
    Render,
    /// Compare each node with the code that changed in the repository its page is read against,
    /// since the `x-commit` it is checked against; needs git.
    Stale(usize),
}

/// `--json` may stand anywhere; it is checked before parsing so even a usage error can be JSON.
pub fn wants_json(arguments: &[OsString]) -> bool {
    arguments.iter().any(|argument| argument == JSON_FLAG)
}

/// The format the arguments ask for; a usage error is reported in the same format.
pub fn requested_format(arguments: &[OsString]) -> AnswerFormat {
    if wants_json(arguments) {
        return AnswerFormat::Json;
    }
    AnswerFormat::Text
}

/// `json` asks for JSON on stdout instead of text lines.
#[derive(Debug, PartialEq)]
pub struct Launch {
    pub command: Command,
    pub json: bool,
}

/// How a command writes its answer: plain text or `--json`.
#[derive(Clone, Copy)]
pub enum AnswerFormat {
    Text,
    Json,
}

impl AnswerFormat {
    pub fn is_json(self) -> bool {
        matches!(self, Self::Json)
    }
}

/// `kb tools [command]` describes the commands and needs no bank, so `tools` is not a bank name.
#[derive(Debug, PartialEq)]
pub enum Command {
    Tools(Option<&'static Tool>),
    Bank { bank: String, action: Action },
}

impl Launch {
    pub fn from_arguments(
        arguments: impl IntoIterator<Item = OsString>,
    ) -> Result<Self, LaunchError> {
        let arguments = arguments
            .into_iter()
            .map(OsString::into_string)
            .collect::<Result<Vec<String>, _>>()
            .map_err(|_| LaunchError::Usage("arguments must be UTF-8".into()))?;
        let json = arguments.iter().any(|argument| argument == JSON_FLAG);
        let words: Vec<&str> = arguments
            .iter()
            .map(String::as_str)
            .filter(|word| *word != JSON_FLAG)
            .collect();
        let known = |name: &str| {
            tool(name).ok_or_else(|| LaunchError::Usage(format!("unknown command {name:?}")))
        };
        let command = match words.as_slice() {
            ["tools"] => Command::Tools(None),
            ["tools", name] => Command::Tools(Some(known(name)?)),
            [bank, name, rest @ ..] => {
                let tool = known(name)?;
                let values = tool.values(rest).map_err(LaunchError::Usage)?;
                Command::Bank {
                    bank: (*bank).into(),
                    action: action(tool.name, values)?,
                }
            }
            _ => return Err(LaunchError::Usage("expected a bank and a command".into())),
        };
        Ok(Self { command, json })
    }

    pub fn answer_format(&self) -> AnswerFormat {
        if self.json {
            return AnswerFormat::Json;
        }
        AnswerFormat::Text
    }
}

/// The table has checked how many values there are; this turns them into the action.
fn action(command: &str, values: Vec<String>) -> Result<Action, LaunchError> {
    let mut values = values.into_iter();
    let value = values.next();
    let id = || value.clone().unwrap_or_default();
    let query = match command {
        "render" => return Ok(Action::Render),
        "stale" => return Ok(Action::Stale(count(value.as_deref(), DEFAULT_STALE)?)),
        "list" => Query::List(count(value.as_deref(), DEFAULT_LIST)?),
        "missing" => Query::Missing,
        "top" => Query::Top(count(value.as_deref(), DEFAULT_TOP)?),
        "search" => Query::Search(id(), count(values.next().as_deref(), DEFAULT_SEARCH)?),
        "show" if values.next().is_some() => Query::ShowFull(id()),
        "show" => Query::Show(id()),
        "depends-on" => Query::DependsOn(id()),
        "dependents" => Query::Dependents(id()),
        "children" => Query::Children(id()),
        _ => return Err(LaunchError::Usage(format!("unknown command {command:?}"))),
    };
    Ok(Action::Ask(query))
}

fn count(value: Option<&str>, default: usize) -> Result<usize, LaunchError> {
    value
        .map(positive)
        .transpose()
        .map(|count| count.unwrap_or(default))
}

fn positive(count: &str) -> Result<usize, LaunchError> {
    count
        .parse()
        .ok()
        .filter(|count| *count > 0)
        .ok_or_else(|| LaunchError::Usage(format!("{count:?} is not a positive count")))
}

/// `$XDG_DATA_HOME/knowledge-bank/<bank>`, or `~/.local/share/knowledge-bank/<bank>` as the XDG spec says.
pub fn bank_dir(
    bank: &str,
    xdg_data_home: Option<OsString>,
    home: Option<OsString>,
) -> Result<PathBuf, LaunchError> {
    if bank.is_empty() || bank.starts_with('.') || bank.contains('/') {
        return Err(LaunchError::Usage(format!("{bank:?} is not a bank name")));
    }
    let data = xdg_data_home
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| home.map(|home| PathBuf::from(home).join(".local/share")))
        .ok_or(LaunchError::NoDataFolder)?;
    Ok(data.join(BANKS_FOLDER).join(bank))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn launch(words: &[&str]) -> Result<Launch, LaunchError> {
        Launch::from_arguments(words.iter().map(OsString::from))
    }

    fn action(words: &[&str]) -> Result<Action, LaunchError> {
        match launch(words)?.command {
            Command::Bank { action, .. } => Ok(action),
            Command::Tools(_) => panic!("{words:?} parsed as kb tools"),
        }
    }

    #[test]
    fn a_command_with_an_id_asks_about_that_node() {
        let parsed = launch(&["weather", "dependents", "station/overview"]);
        let action = Action::Ask(Query::Dependents("station/overview".into()));
        let command = Command::Bank {
            bank: "weather".into(),
            action,
        };
        assert_eq!(
            parsed,
            Ok(Launch {
                command,
                json: false
            })
        );
    }

    #[test]
    fn json_may_stand_anywhere_and_is_not_a_word_of_the_command() {
        let words = ["weather", "search", "--json", "error handling", "3"];
        assert!(launch(&words).expect("parses").json);
        let wanted = Action::Ask(Query::Search("error handling".into(), 3));
        assert_eq!(action(&words), Ok(wanted));
    }

    #[test]
    fn missing_list_and_render_need_no_id() {
        let missing = action(&["weather", "missing"]);
        assert_eq!(missing, Ok(Action::Ask(Query::Missing)));
        let list = action(&["weather", "list"]);
        assert_eq!(list, Ok(Action::Ask(Query::List(DEFAULT_LIST))));
        let fifty = action(&["weather", "list", "50"]);
        assert_eq!(fifty, Ok(Action::Ask(Query::List(50))));
        let render = action(&["weather", "render"]);
        assert_eq!(render, Ok(Action::Render));
    }

    #[test]
    fn stale_takes_an_optional_count() {
        assert_eq!(
            action(&["weather", "stale"]),
            Ok(Action::Stale(DEFAULT_STALE))
        );
        assert_eq!(action(&["weather", "stale", "50"]), Ok(Action::Stale(50)));
        assert!(matches!(
            action(&["weather", "stale", "0"]),
            Err(LaunchError::Usage(_))
        ));
    }

    #[test]
    fn search_takes_one_text_and_an_optional_count() {
        let wanted = Ok(Action::Ask(Query::Search(
            "error handling".into(),
            DEFAULT_SEARCH,
        )));
        assert_eq!(action(&["weather", "search", "error handling"]), wanted);
        let unquoted = action(&["weather", "search", "error", "handling"]);
        assert!(
            matches!(unquoted, Err(LaunchError::Usage(_))),
            "a second word is a count"
        );
        assert!(matches!(
            action(&["weather", "search"]),
            Err(LaunchError::Usage(_))
        ));
        assert!(matches!(
            action(&["weather", "search", " "]),
            Err(LaunchError::Usage(_))
        ));
    }

    #[test]
    fn top_takes_an_optional_positive_count() {
        assert_eq!(
            action(&["weather", "top"]),
            Ok(Action::Ask(Query::Top(DEFAULT_TOP)))
        );
        assert_eq!(
            action(&["weather", "top", "12"]),
            Ok(Action::Ask(Query::Top(12)))
        );
        for bad in ["0", "-1", "five"] {
            assert!(
                matches!(action(&["weather", "top", bad]), Err(LaunchError::Usage(_))),
                "{bad}"
            );
        }
    }

    #[test]
    fn tools_needs_no_bank_and_knows_only_table_commands() {
        let all = launch(&["tools"]).map(|launch| launch.command);
        assert_eq!(all, Ok(Command::Tools(None)));
        let one = launch(&["tools", "top"]).map(|launch| launch.command);
        assert_eq!(one, Ok(Command::Tools(tool("top"))));
        assert!(matches!(
            launch(&["tools", "nope"]),
            Err(LaunchError::Usage(_))
        ));
    }

    #[test]
    fn every_command_in_the_tool_table_parses() {
        use crate::tools::Input;
        for tool in TOOLS {
            let mut words = vec!["weather", tool.name];
            words.extend(tool.arguments.iter().map(|argument| match argument.input {
                Input::Id => "a/overview",
                Input::Count { .. } => "3",
                Input::Text => "word",
                Input::Flag(flag) => flag,
            }));
            assert!(launch(&words).is_ok(), "{} does not parse", tool.name);
        }
    }

    #[test]
    fn an_unknown_command_or_a_missing_id_is_a_usage_error() {
        for words in [
            &["weather", "frobnicate", "x"][..],
            &["weather", "show"],
            &["weather"],
            &[],
        ] {
            assert!(
                matches!(launch(words), Err(LaunchError::Usage(_))),
                "{words:?} was accepted"
            );
        }
    }

    #[test]
    fn bank_falls_back_to_local_share_without_xdg() {
        let dir = bank_dir("weather", None, Some("/home/me".into()));
        assert_eq!(
            dir,
            Ok(PathBuf::from(
                "/home/me/.local/share/knowledge-bank/weather"
            ))
        );
    }

    #[test]
    fn an_absolute_xdg_data_home_wins_and_a_relative_one_is_ignored() {
        let home = || Some(OsString::from("/home/me"));
        assert_eq!(
            bank_dir("weather", Some("/data".into()), home()),
            Ok(PathBuf::from("/data/knowledge-bank/weather"))
        );
        assert_eq!(
            bank_dir("weather", Some("data".into()), home()),
            Ok(PathBuf::from(
                "/home/me/.local/share/knowledge-bank/weather"
            ))
        );
    }

    #[test]
    fn a_bank_name_that_is_a_path_is_rejected() {
        for name in ["", "..", "a/b", ".hidden"] {
            let result = bank_dir(name, None, Some("/home/me".into()));
            assert!(
                matches!(result, Err(LaunchError::Usage(_))),
                "{name} was accepted"
            );
        }
    }

    #[test]
    fn without_any_data_folder_the_bank_cannot_be_found() {
        assert_eq!(
            bank_dir("weather", None, None),
            Err(LaunchError::NoDataFolder)
        );
    }
}
