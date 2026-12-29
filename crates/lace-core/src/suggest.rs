use crate::action::{Action, Key, Mods, NamedKey};

const COUNT: usize = 3;
const LONGEST_WORD: usize = 32;

/// Follows the word being typed and finds longer words that start with it.
///
/// A terminal has no text to query, so this only knows what Lace itself typed.
/// It keeps the current word and nothing else: words are never learned.
#[derive(Debug)]
pub(crate) struct Suggester {
    commands: Vec<&'static str>,
    code: Vec<&'static str>,
    prose: Vec<&'static str>,
    word: String,
    /// False while the cursor may be inside a word Lace did not see.
    known: bool,
    /// True where a shell expects a command.
    at_command: bool,
}

impl Default for Suggester {
    fn default() -> Self {
        let list = |text: &'static str| text.split_whitespace().collect();
        Self {
            commands: list(include_str!("words/commands.txt")),
            code: list(include_str!("words/code.txt")),
            prose: list(include_str!("words/prose.txt")),
            word: String::with_capacity(LONGEST_WORD),
            known: true,
            at_command: true,
        }
    }
}

impl Suggester {
    pub fn word(&self) -> &str {
        &self.word
    }

    pub fn forget(&mut self) {
        self.word.clear();
        self.known = false;
        self.at_command = false;
    }

    pub fn start_line(&mut self) {
        self.word.clear();
        self.known = true;
        self.at_command = true;
    }

    pub fn follow(&mut self, actions: &[Action]) {
        for action in actions {
            match *action {
                Action::Text(c) => self.typed(c),
                Action::Key { key, mods } => self.pressed(key, mods),
                Action::Paste | Action::Emoji => self.forget(),
                _ => {}
            }
        }
    }

    fn typed(&mut self, c: char) {
        if c.is_ascii_alphanumeric() || c == '_' {
            if self.word.len() == LONGEST_WORD {
                self.forget();
            }
            if self.known {
                self.word.push(c);
            }
            return;
        }
        self.at_command = match c {
            '|' | ';' | '&' => true,
            ' ' => self.word == "sudo" || (self.at_command && self.word.is_empty()),
            _ => false,
        };
        self.word.clear();
        self.known = true;
    }

    fn pressed(&mut self, key: Key, mods: Mods) {
        match key {
            Key::Named(NamedKey::Backspace) if mods == Mods::NONE => {
                if self.word.pop().is_none() {
                    self.forget();
                }
            }
            Key::Named(NamedKey::Enter) => self.start_line(),
            // These leave an empty line at a shell prompt.
            Key::Char('c' | 'd' | 'u') if mods == Mods::CTRL => self.start_line(),
            _ => self.forget(),
        }
    }

    pub fn suggestions(&self) -> Vec<String> {
        if self.word.is_empty() {
            return Vec::new();
        }
        let (first, last) = if self.at_command {
            (&self.commands, &self.code)
        } else {
            (&self.code, &self.commands)
        };
        // Alternating keeps ordinary words visible next to code.
        let mut first = self.matches(first);
        let mut prose = self.matches(&self.prose);
        let mut found = Vec::with_capacity(COUNT);
        loop {
            let pair = [first.next(), prose.next()];
            if pair.iter().all(Option::is_none) {
                break;
            }
            found.extend(pair.into_iter().flatten());
        }
        found.extend(self.matches(last));

        let mut unique: Vec<String> = Vec::with_capacity(COUNT);
        for word in found {
            if unique.len() == COUNT {
                break;
            }
            if !unique.contains(&word) {
                unique.push(word);
            }
        }
        unique
    }

    fn matches<'a>(&'a self, words: &'a [&'static str]) -> impl Iterator<Item = String> + 'a {
        words.iter().filter_map(|word| complete(&self.word, word))
    }
}

/// Continues `typed` to form `word`. The result always starts with exactly what
/// was typed, so accepting it never needs to delete.
fn complete(typed: &str, word: &str) -> Option<String> {
    let (start, rest) = word.split_at_checked(typed.len())?;
    if rest.is_empty() {
        return None;
    }
    if start == typed {
        return Some(word.to_owned());
    }
    let has_capitals = word.bytes().any(|b| b.is_ascii_uppercase());
    if has_capitals || !start.eq_ignore_ascii_case(typed) {
        return None;
    }
    let shouting = typed.len() > 1 && !typed.bytes().any(|b| b.is_ascii_lowercase());
    let rest = if shouting {
        rest.to_ascii_uppercase()
    } else {
        rest.to_owned()
    };
    Some(format!("{typed}{rest}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn word_lists_are_clean() {
        let lists = Suggester::default();
        for list in [&lists.commands, &lists.code, &lists.prose] {
            let mut seen = HashSet::new();
            for word in list {
                assert!(seen.insert(word), "{word} is listed twice");
                assert!((2..=LONGEST_WORD).contains(&word.len()), "{word}");
                assert!(
                    word.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'),
                    "{word}"
                );
            }
        }
    }

    #[test]
    fn completion_keeps_what_was_typed() {
        let complete = |typed, word| complete(typed, word).unwrap_or_default();
        assert_eq!(complete("gi", "git"), "git");
        assert_eq!(complete("Gi", "git"), "Git");
        assert_eq!(complete("GI", "git"), "GIT");
        assert_eq!(complete("Str", "String"), "String");
        assert_eq!(complete("str", "String"), "");
        assert_eq!(complete("git", "git"), "");
        assert_eq!(complete("gitx", "git"), "");
    }
}
