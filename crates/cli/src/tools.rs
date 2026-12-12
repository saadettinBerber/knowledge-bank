//! Every `kb` command as data: the parser, the usage text and `kb tools` all read this one table,
//! so the description an agent gets cannot drift from what the parser accepts.
use crate::query::{
    CHILD_FIELDS, LIST_FIELDS, MISSING_FIELDS, RELATION_FIELDS, SEARCH_FIELDS, STALE_FIELDS,
    TOP_FIELDS,
};
use serde_json::{Map, Value, json};

pub const DEFAULT_TOP: usize = 5;
pub const DEFAULT_LIST: usize = 20;
pub const DEFAULT_SEARCH: usize = 20;
pub const DEFAULT_STALE: usize = 20;
const BANK_DESCRIPTION: &str = "Bank name: a folder (or symlink to one) under $XDG_DATA_HOME/knowledge-bank, by default ~/.local/share/knowledge-bank.";
const SHOW_FIELDS: &[&str] = &[
    "id",
    "kind",
    "title",
    "description",
    "parent",
    "status",
    "markdown",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Input {
    /// A node id.
    Id,
    /// A positive whole number, `default` when left out.
    Count { default: usize },
    /// Free text in one argument; quoted on the command line when it has spaces.
    Text,
    /// An optional literal switch, passed verbatim in the command template.
    Flag(&'static str),
}

#[derive(Debug, PartialEq)]
pub struct Argument {
    pub name: &'static str,
    pub description: &'static str,
    pub input: Input,
    pub required: bool,
}

#[derive(Debug, PartialEq)]
pub enum Output {
    /// A node summary, optionally accompanied by its original Markdown.
    Record,
    /// A list of objects with these fields (tab-separated lines in text).
    Rows(&'static [&'static str]),
    /// A one-line summary of work done.
    Summary,
}

#[derive(Debug, PartialEq)]
pub struct Tool {
    pub name: &'static str,
    pub description: &'static str,
    pub arguments: &'static [Argument],
    pub output: Output,
}

const ID: Argument = Argument {
    name: "id",
    description: "Node id: the page's path in the bank without .md, e.g. station/overview.",
    input: Input::Id,
    required: true,
};

pub const TOOLS: &[Tool] = &[
    Tool {
        name: "list",
        description: "Written nodes with their kind and title, sorted by id: the first 20 unless a count is given, so a big bank does not flood the context. `omitted` says how many were left out.",
        arguments: &[Argument {
            name: "count",
            description: "How many nodes to return; 20 when left out.",
            input: Input::Count {
                default: DEFAULT_LIST,
            },
            required: false,
        }],
        output: Output::Rows(LIST_FIELDS),
    },
    Tool {
        name: "top",
        description: "The nodes with the highest PageRank: the ones most others depend on, directly or not. Unwritten relation targets are ranked too (kind \"unwritten\").",
        arguments: &[Argument {
            name: "count",
            description: "How many nodes to return; 5 when left out.",
            input: Input::Count {
                default: DEFAULT_TOP,
            },
            required: false,
        }],
        output: Output::Rows(TOP_FIELDS),
    },
    Tool {
        name: "search",
        description: "Written nodes whose title, description or page body contains the text, ignoring case: the first 20 hits unless a count is given. Each hit names the field that matched first and quotes the matching line. `omitted` says how many hits were left out.",
        arguments: &[
            Argument {
                name: "text",
                description: "Text to look for, as one argument; several words are searched as one phrase.",
                input: Input::Text,
                required: true,
            },
            Argument {
                name: "count",
                description: "How many hits to return; 20 when left out.",
                input: Input::Count {
                    default: DEFAULT_SEARCH,
                },
                required: false,
            },
        ],
        output: Output::Rows(SEARCH_FIELDS),
    },
    Tool {
        name: "show",
        description: "Show a node's kind, title, description and parent. With --full, JSON also includes the original Markdown in `markdown`. An unwritten target has status \"not written yet\" and no Markdown.",
        arguments: &[
            ID,
            Argument {
                name: "full",
                description: "Pass --full to read the whole page including YAML front matter. Omit for a summary.",
                input: Input::Flag("--full"),
                required: false,
            },
        ],
        output: Output::Record,
    },
    Tool {
        name: "depends-on",
        description: "What the node depends on: one relation per item, with the target as id.",
        arguments: &[ID],
        output: Output::Rows(RELATION_FIELDS),
    },
    Tool {
        name: "dependents",
        description: "What depends on the node, i.e. what a change to it may affect: one relation per item, with the source as id.",
        arguments: &[ID],
        output: Output::Rows(RELATION_FIELDS),
    },
    Tool {
        name: "children",
        description: "The nodes directly under this node in the bank's folder tree.",
        arguments: &[ID],
        output: Output::Rows(CHILD_FIELDS),
    },
    Tool {
        name: "missing",
        description: "Ids that relations point to but nobody has written yet.",
        arguments: &[],
        output: Output::Rows(MISSING_FIELDS),
    },
    Tool {
        name: "stale",
        description: "Nodes that may no longer match the code: they cite (x-paths file or folder, or an XxxTest name) a file that changed in the repository the page is read against, since the x-commit it is checked against (cause \"changed\", detail lists the files), then the nodes that directly depend on them, in any subsystem (cause \"depends-on\"). A page is read against the nearest `type: Subsystem` overview above it and falls back to index.md; a subsystem that names x-repo must name x-commit. Only committed changes count. The first 20 rows unless a count is given; `omitted` says how many were left out.",
        arguments: &[Argument {
            name: "count",
            description: "How many rows to return; 20 when left out.",
            input: Input::Count {
                default: DEFAULT_STALE,
            },
            required: false,
        }],
        output: Output::Rows(STALE_FIELDS),
    },
    Tool {
        name: "render",
        description: "Regenerates the bank's html/ folder (Notion-style pages and an offline graph) in the view named by x-view in the bank's index.md: software-concerns (the default) or principles. Writes files; warnings about code paths missing from the repository each page is read against go to stderr.",
        arguments: &[],
        output: Output::Summary,
    },
];

/// Every command in the shape of MCP's `tools/list` result.
pub fn definitions() -> Value {
    let tools: Vec<Value> = TOOLS.iter().map(Tool::definition).collect();
    json!({ "tools": tools })
}

pub fn tool(name: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|tool| tool.name == name)
}

impl Tool {
    /// `top [count]`, `show <id> [--full]`, `search "<text>" [count]`: how the command is written after
    /// the bank; text is quoted because it must stay one argument.
    pub fn signature(&self) -> String {
        self.arguments
            .iter()
            .fold(self.name.to_string(), |line, argument| {
                match (argument.required, argument.input) {
                    (true, Input::Text) => format!("{line} \"<{}>\"", argument.name),
                    (true, _) => format!("{line} <{}>", argument.name),
                    (false, Input::Flag(flag)) => format!("{line} [{flag}]"),
                    (false, _) => format!("{line} [{}]", argument.name),
                }
            })
    }

    /// MCP's tool fields (`name`, `description`, `inputSchema`, `outputSchema`) plus `command`:
    /// the argv to run, whose `{placeholders}` take the input values (leave out optional ones
    /// not given). Its `--json` makes stdout match `outputSchema`.
    pub fn definition(&self) -> Value {
        let mut command = vec!["kb".to_string(), "{bank}".into(), self.name.into()];
        command.extend(
            self.arguments
                .iter()
                .map(|argument| format!("{{{}}}", argument.name)),
        );
        command.push("--json".into());
        let mut properties = Map::new();
        properties.insert(
            "bank".into(),
            json!({"type": "string", "description": BANK_DESCRIPTION}),
        );
        let mut required = vec!["bank"];
        for argument in self.arguments {
            let mut schema = match argument.input {
                Input::Id => json!({"type": "string"}),
                Input::Count { default } => {
                    json!({"type": "integer", "minimum": 1, "default": default})
                }
                Input::Text => json!({"type": "string", "minLength": 1}),
                Input::Flag(flag) => json!({"type": "string", "const": flag}),
            };
            schema["description"] = json!(argument.description);
            properties.insert(argument.name.into(), schema);
            if argument.required {
                required.push(argument.name);
            }
        }
        json!({
            "name": self.name,
            "description": self.description,
            "command": command,
            "inputSchema": {
                "type": "object",
                "properties": properties,
                "required": required,
                "additionalProperties": false,
            },
            "outputSchema": self.output.schema(),
        })
    }

    /// Validate the words and return them in table order, even when a flag precedes the id.
    pub fn values(&self, words: &[&str]) -> Result<Vec<String>, String> {
        let blank_text = self
            .arguments
            .iter()
            .zip(words)
            .any(|(argument, word)| argument.input == Input::Text && word.trim().is_empty());
        if blank_text {
            return Err(format!("{} needs a text that is not blank", self.name));
        }
        let required = self
            .arguments
            .iter()
            .filter(|argument| argument.required)
            .count();
        let usage = || format!("expected: kb <bank> {}", self.signature());
        if words.len() < required || words.len() > self.arguments.len() {
            return Err(usage());
        }
        let values = words.iter().map(|word| word.to_string());
        if let Some(Input::Flag(flag)) = self.arguments.last().map(|arg| arg.input) {
            let (mut positional, flags): (Vec<_>, Vec<_>) = values.partition(|word| word != flag);
            if positional.len() != required {
                return Err(usage());
            }
            positional.extend(flags);
            return Ok(positional);
        }
        Ok(values.collect())
    }
}

impl Output {
    fn schema(&self) -> Value {
        match self {
            Self::Record => object_schema(SHOW_FIELDS, &["id"]),
            Self::Summary => object_schema(&["summary"], &["summary"]),
            Self::Rows(fields) => json!({
                "type": "object",
                "properties": {
                    "items": {"type": "array", "items": object_schema(fields, fields)},
                    "omitted": {"type": "integer", "description": "Rows left out by the count."},
                },
                "required": ["items", "omitted"],
            }),
        }
    }
}

fn object_schema(fields: &[&str], required: &[&str]) -> Value {
    let properties: Map<String, Value> = fields
        .iter()
        .map(|field| {
            let kind = match *field {
                "place" => "integer",
                "rank" => "number",
                _ => "string",
            };
            (field.to_string(), json!({ "type": kind }))
        })
        .collect();
    json!({"type": "object", "properties": properties, "required": required})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_has_a_unique_name_and_a_description() {
        let mut names: Vec<&str> = TOOLS.iter().map(|tool| tool.name).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), TOOLS.len());
        assert!(TOOLS.iter().all(|tool| !tool.description.is_empty()));
    }

    #[test]
    fn the_skill_shows_every_command_as_it_runs() {
        let skill = include_str!("../../../skills/kb/SKILL.md");
        for tool in TOOLS {
            let line = format!("`kb <bank> {} --json`", tool.signature());
            assert!(skill.contains(&line), "skills/kb/SKILL.md lacks {line}");
        }
    }

    #[test]
    fn a_definition_has_mcp_fields_and_a_command_template() {
        let top = tool("top").expect("top exists").definition();
        assert_eq!(top["name"], "top");
        assert_eq!(
            top["command"],
            json!(["kb", "{bank}", "top", "{count}", "--json"])
        );
        assert_eq!(top["inputSchema"]["required"], json!(["bank"]));
        assert_eq!(
            top["inputSchema"]["properties"]["count"]["default"],
            DEFAULT_TOP
        );
        let row = &top["outputSchema"]["properties"]["items"]["items"];
        assert_eq!(row["properties"]["rank"]["type"], "number");
        assert_eq!(
            definitions()["tools"].as_array().map(Vec::len),
            Some(TOOLS.len())
        );
    }

    #[test]
    fn values_follow_the_table() {
        let show = tool("show").expect("show exists");
        assert_eq!(show.values(&["a/b"]), Ok(vec!["a/b".to_string()]));
        assert!(show.values(&[]).is_err());
        assert!(show.values(&["a", "b"]).is_err());
        let top = tool("top").expect("top exists");
        assert_eq!(top.values(&[]), Ok(vec![]));
        let search = tool("search").expect("search exists");
        assert_eq!(
            search.values(&["two words"]),
            Ok(vec!["two words".to_string()])
        );
        assert!(search.values(&[" "]).is_err());
        assert_eq!(search.signature(), r#"search "<text>" [count]"#);
        assert_eq!(top.signature(), "top [count]");
    }
}
