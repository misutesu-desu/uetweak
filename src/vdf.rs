// Valve KeyValues text format, as used by libraryfolders.vdf and appmanifest_*.acf.
// Only the subset Steam writes for these files: quoted keys and values, nested braces.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Str(String),
    Obj(BTreeMap<String, Value>),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Obj(map) => map
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
                .map(|(_, v)| v),
            Value::Str(_) => None,
        }
    }

    pub fn str(&self, key: &str) -> Option<&str> {
        match self.get(key)? {
            Value::Str(s) => Some(s),
            Value::Obj(_) => None,
        }
    }

    pub fn children(&self) -> impl Iterator<Item = (&String, &Value)> {
        let map = match self {
            Value::Obj(map) => Some(map),
            Value::Str(_) => None,
        };
        map.into_iter().flatten()
    }
}

enum Token {
    Str(String),
    Open,
    Close,
}

fn tokenize(text: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' => tokens.push(Token::Open),
            '}' => tokens.push(Token::Close),
            '"' => {
                let mut s = String::new();
                loop {
                    match chars.next() {
                        Some('\\') => match chars.next() {
                            Some('n') => s.push('\n'),
                            Some('t') => s.push('\t'),
                            Some(other) => s.push(other),
                            None => return Err("unterminated escape".into()),
                        },
                        Some('"') => break,
                        Some(other) => s.push(other),
                        None => return Err("unterminated string".into()),
                    }
                }
                tokens.push(Token::Str(s));
            }
            '/' if chars.peek() == Some(&'/') => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            c if c.is_whitespace() => {}
            other => return Err(format!("unexpected character {other:?}")),
        }
    }
    Ok(tokens)
}

fn parse_obj(tokens: &mut std::vec::IntoIter<Token>, top: bool) -> Result<Value, String> {
    let mut map = BTreeMap::new();
    loop {
        let key = match tokens.next() {
            Some(Token::Str(k)) => k,
            Some(Token::Close) if !top => return Ok(Value::Obj(map)),
            None if top => return Ok(Value::Obj(map)),
            _ => return Err("expected key".into()),
        };
        let value = match tokens.next() {
            Some(Token::Str(v)) => Value::Str(v),
            Some(Token::Open) => parse_obj(tokens, false)?,
            _ => return Err(format!("expected value for {key:?}")),
        };
        map.insert(key, value);
    }
}

pub fn parse(text: &str) -> Result<Value, String> {
    let mut tokens = tokenize(text)?.into_iter();
    parse_obj(&mut tokens, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_library_folders() {
        let text = r#""libraryfolders"
{
	"0"
	{
		"path"		"C:\\Program Files (x86)\\Steam"
		"apps"
		{
			"228980"		"245987471"
		}
	}
	"1" { "path" "D:\\SteamLibrary" }
}"#;
        let root = parse(text).unwrap();
        let libs = root.get("libraryfolders").unwrap();
        let paths: Vec<_> = libs.children().filter_map(|(_, v)| v.str("path")).collect();
        assert_eq!(paths, ["C:\\Program Files (x86)\\Steam", "D:\\SteamLibrary"]);
    }

    #[test]
    fn rejects_truncated_file() {
        assert!(parse("\"AppState\" { \"name\" \"x").is_err());
        assert!(parse("\"AppState\" { \"name\" \"x\"").is_err());
    }
}
