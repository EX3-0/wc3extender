
use std::collections::HashMap;

use super::io::{Error, Result};

const TRIGSTR_PREFIX: &str = "TRIGSTR_";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TriggerString {
    pub empty_line_count: u32,
    pub key: u32,
    pub key_precision: u32,
    pub comment: Option<String>,
    pub value: Option<String>,
}

impl TriggerString {
    fn read_from(lines: &[&str], idx: &mut usize) -> Result<Option<Self>> {
        let mut ts = TriggerString::default();

        loop {
            if *idx >= lines.len() {
                return Ok(None);
            }
            let line = lines[*idx];
            if let Some(rest) = line.strip_prefix("STRING ") {
                *idx += 1;
                let key_text = rest.trim();
                ts.key = key_text.parse::<u32>().unwrap_or(0);
                ts.key_precision = key_text.chars().count() as u32;

                let mut first = true;
                loop {
                    if *idx >= lines.len() {
                        return Err(Error::InvalidData(
                            "Expected opening brace or comment.".to_string(),
                        ));
                    }
                    let line = lines[*idx];
                    *idx += 1;
                    if line == "{" {
                        break;
                    }
                    if line.starts_with("//") || ts.comment.is_some() {
                        if first {
                            ts.comment = Some(line[2..].to_string());
                            first = false;
                        } else {
                            let mut c = ts.comment.take().unwrap_or_default();
                            c.push_str("\r\n");
                            c.push_str(line);
                            ts.comment = Some(c);
                        }
                        continue;
                    }
                    return Err(Error::InvalidData(
                        "Expected opening brace or comment.".to_string(),
                    ));
                }

                let mut first = true;
                loop {
                    if *idx >= lines.len() {
                        break;
                    }
                    let line = lines[*idx];
                    *idx += 1;
                    if line == "}" {
                        break;
                    }
                    if first {
                        ts.value = Some(line.to_string());
                        first = false;
                    } else {
                        let mut v = ts.value.take().unwrap_or_default();
                        v.push_str("\r\n");
                        v.push_str(line);
                        ts.value = Some(v);
                    }
                }

                return Ok(Some(ts));
            }
            *idx += 1;
            ts.empty_line_count += 1;
        }
    }

    pub fn write_to(&self, out: &mut Vec<String>) {
        for _ in 0..self.empty_line_count {
            out.push(String::new());
        }
        if let Some(value) = &self.value {
            let key = format!("{:0width$}", self.key, width = self.key_precision as usize);
            out.push(format!("STRING {key}"));
            if let Some(comment) = &self.comment {
                out.push(format!("//{comment}"));
            }
            out.push("{".to_string());
            out.push(value.clone());
            out.push("}".to_string());
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct TriggerStrings {
    pub strings: Vec<TriggerString>,
    lookup: HashMap<u32, TriggerString>,
}

impl TriggerStrings {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn parse(text: &str) -> Result<Self> {
        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        let lines: Vec<&str> = normalized.split('\n').collect();
        let mut idx = 0usize;
        let mut out = Self::new();
        while idx < lines.len() {
            match TriggerString::read_from(&lines, &mut idx)? {
                Some(ts) => {
                    out.lookup.insert(ts.key, ts.clone());
                    out.strings.push(ts);
                }
                None => break,
            }
        }
        Ok(out)
    }

    pub fn read(&self, s: &str) -> Result<String> {
        let key = match s
            .strip_prefix(TRIGSTR_PREFIX)
            .and_then(|rest| rest.parse::<u32>().ok())
        {
            Some(k) => k,
            None => return Ok(s.to_string()),
        };
        match self.strings.iter().find(|ts| ts.key == key) {
            Some(ts) => Ok(ts.value.clone().unwrap_or_else(|| s.to_string())),
            None => Err(Error::InvalidData(format!(
                "No trigger string with key {key}."
            ))),
        }
    }

    pub fn from_id(&self, id: u32) -> Option<&TriggerString> {
        self.lookup.get(&id)
    }

    pub fn write_to_string(&self) -> String {
        let mut lines: Vec<String> = Vec::new();
        for s in &self.strings {
            s.write_to(&mut lines);
        }
        let mut out = String::new();
        for line in lines {
            out.push_str(&line);
            out.push_str("\r\n");
        }
        out
    }
}
