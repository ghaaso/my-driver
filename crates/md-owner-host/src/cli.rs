//! Owner unit: md-x-int-host
//! A small command-line reader for the three binaries: `--flag value` pairs, a few `--switch` flags, and positional words. Anything
//! it does not know, a flag given twice, a flag without its value and a switch given a value are usage errors (exit status 2).

use std::collections::BTreeMap;

use crate::sim::SimError;

#[derive(Debug, Default)]
pub struct Args {
    flags: BTreeMap<String, String>,
    switches: Vec<String>,
    pub positional: Vec<String>,
}

impl Args {
    /// Reads `args` (without the program name). `valued` are the flags that take a value, `switches` the ones that do not.
    pub fn parse(args: &[String], valued: &[&str], switches: &[&str]) -> Result<Self, SimError> {
        let mut out = Self::default();
        let mut it = args.iter();
        while let Some(arg) = it.next() {
            let Some(name) = arg.strip_prefix("--") else {
                out.positional.push(arg.clone());
                continue;
            };
            if switches.contains(&name) {
                if out.switches.iter().any(|s| s == name) {
                    return Err(SimError::Usage(format!("--{name} is given twice")));
                }
                out.switches.push(name.to_owned());
            } else if valued.contains(&name) {
                let value = it.next().ok_or_else(|| SimError::Usage(format!("--{name} needs a value")))?;
                if out.flags.insert(name.to_owned(), value.clone()).is_some() {
                    return Err(SimError::Usage(format!("--{name} is given twice")));
                }
            } else {
                return Err(SimError::Usage(format!("unknown flag --{name}")));
            }
        }
        Ok(out)
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.flags.get(name).map(String::as_str)
    }

    pub fn require(&self, name: &str) -> Result<&str, SimError> {
        self.get(name).ok_or_else(|| SimError::Usage(format!("--{name} is missing")))
    }

    pub fn has(&self, name: &str) -> bool {
        self.switches.iter().any(|s| s == name)
    }

    /// A flag's value as a number.
    pub fn number<N: std::str::FromStr>(&self, name: &str) -> Result<Option<N>, SimError> {
        self.get(name).map(|v| v.parse::<N>().map_err(|_| SimError::Usage(format!("--{name} {v:?} is not a number")))).transpose()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn flags_switches_and_words_are_read() -> Result<(), SimError> {
        let a = Args::parse(&words("play --data d --strict file.json"), &["data"], &["strict"])?;
        assert_eq!(a.get("data"), Some("d"));
        assert!(a.has("strict"));
        assert_eq!(a.positional, ["play", "file.json"]);
        assert_eq!(a.number::<u32>("data").err().map(|e| e.exit_code()), Some(2));
        Ok(())
    }

    #[test]
    fn odd_command_lines_are_usage_errors() {
        for line in ["--nope", "--data", "--data a --data b", "--strict --strict"] {
            let e = Args::parse(&words(line), &["data"], &["strict"]).err();
            assert_eq!(e.map(|e| e.exit_code()), Some(2), "{line}");
        }
    }
}
