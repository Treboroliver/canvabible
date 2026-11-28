use anyhow::{Context, Result};
use quick_xml::events::Event;
use quick_xml::Reader;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use zip::ZipArchive;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrongSearchResult {
    pub query: String,
    pub used_unpointed_fallback: bool,
    pub total_matches: usize,
    pub entries: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct StrongEngine {
    paragraphs: Vec<String>,
    paragraphs_lower: Vec<String>,
    paragraphs_unpointed: Vec<String>,
}

impl StrongEngine {
    /// Loads a `.docx` file directly in pure Rust using `zip` + `quick-xml`.
    pub fn load_from_docx<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path_ref = path.as_ref();
        let file = File::open(path_ref)
            .with_context(|| format!("Erro ao abrir DOCX: {}", path_ref.display()))?;
        let mut archive = ZipArchive::new(file)
            .with_context(|| format!("Arquivo DOCX inválido: {}", path_ref.display()))?;

        let mut xml_content = String::new();
        {
            let mut doc_xml = archive
                .by_name("word/document.xml")
                .context("word/document.xml não encontrado no DOCX")?;
            doc_xml
                .read_to_string(&mut xml_content)
                .context("Erro ao ler word/document.xml")?;
        }

        let mut reader = Reader::from_str(&xml_content);
        let mut paragraphs = Vec::with_capacity(40_000);
        let mut current = String::new();
        let mut in_text = false;

        loop {
            match reader.read_event() {
                Ok(Event::Start(ref e)) => match e.local_name().as_ref() {
                    b"p" => current.clear(),
                    b"t" => in_text = true,
                    _ => {}
                },
                Ok(Event::Empty(ref e)) => match e.local_name().as_ref() {
                    b"tab" => current.push('\t'),
                    b"br" => current.push('\n'),
                    _ => {}
                },
                Ok(Event::Text(e)) if in_text => {
                    if let Ok(text) = e.unescape() {
                        current.push_str(&text);
                    }
                }
                Ok(Event::End(ref e)) => match e.local_name().as_ref() {
                    b"t" => in_text = false,
                    b"p" => {
                        let trimmed = current.trim();
                        if !trimmed.is_empty() {
                            paragraphs.push(trimmed.to_string());
                        }
                        current.clear();
                    }
                    _ => {}
                },
                Ok(Event::Eof) => break,
                Err(err) => {
                    anyhow::bail!("Erro ao parsear XML do DOCX: {err}");
                }
                _ => {}
            }
        }

        let paragraphs_lower: Vec<String> = paragraphs.iter().map(|p| p.to_lowercase()).collect();
        let paragraphs_unpointed: Vec<String> =
            paragraphs.iter().map(|p| strip_hebrew_marks(p)).collect();

        Ok(Self {
            paragraphs,
            paragraphs_lower,
            paragraphs_unpointed,
        })
    }

    pub fn total_paragraphs(&self) -> usize {
        self.paragraphs.len()
    }

    /// Searches paragraphs case-insensitively. If no exact match is found and the query contains
    /// Hebrew characters, falls back to matching without niqqud/cantillation marks.
    pub fn search(&self, query: &str, max_results: usize) -> StrongSearchResult {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return StrongSearchResult {
                query: String::new(),
                used_unpointed_fallback: false,
                total_matches: 0,
                entries: Vec::new(),
            };
        }

        let q_lower = trimmed.to_lowercase();
        let mut matches: Vec<String> = Vec::new();
        let mut total_matches = 0usize;

        for (idx, p_lower) in self.paragraphs_lower.iter().enumerate() {
            if p_lower.contains(&q_lower) {
                total_matches += 1;
                if matches.len() < max_results {
                    matches.push(self.paragraphs[idx].clone());
                }
            }
        }

        if total_matches > 0 || !contains_hebrew(trimmed) {
            return StrongSearchResult {
                query: trimmed.to_string(),
                used_unpointed_fallback: false,
                total_matches,
                entries: matches,
            };
        }

        // Hebrew fallback: strip cantillation & niqqud marks
        let q_unpointed = strip_hebrew_marks(trimmed);
        if q_unpointed.is_empty() {
            return StrongSearchResult {
                query: trimmed.to_string(),
                used_unpointed_fallback: true,
                total_matches: 0,
                entries: Vec::new(),
            };
        }

        for (idx, p_unpointed) in self.paragraphs_unpointed.iter().enumerate() {
            if p_unpointed.contains(&q_unpointed) {
                total_matches += 1;
                if matches.len() < max_results {
                    matches.push(self.paragraphs[idx].clone());
                }
            }
        }

        StrongSearchResult {
            query: trimmed.to_string(),
            used_unpointed_fallback: true,
            total_matches,
            entries: matches,
        }
    }
}

pub fn contains_hebrew(s: &str) -> bool {
    s.chars().any(|c| ('\u{0590}'..='\u{05FF}').contains(&c))
}

/// Removes Hebrew cantillation marks (U+0591..=U+05AF) and niqqud vowel points (U+05B0..=U+05C7).
pub fn strip_hebrew_marks(s: &str) -> String {
    s.chars()
        .filter(|&c| !('\u{0591}'..='\u{05C7}').contains(&c))
        .collect()
}
