use anyhow::{Context, Result};
use calamine::{open_workbook, Data, Reader, Xlsx};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InterlinearWord {
    pub posicao: u32,
    pub hebraico: String,
    pub transliteracao: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VerseReference {
    pub sigla: String,
    pub capitulo: String,
    pub versiculo: String,
}

impl VerseReference {
    /// Parses references like "Ge 1:1", "Gn 1.1", or "Ge 1 1".
    pub fn parse(input: &str) -> Option<Self> {
        let normalized = input.trim().replace([':', '.'], " ");
        let mut parts = normalized.split_whitespace();
        let sigla = parts.next()?.to_string();
        let capitulo = normalize_number_str(parts.next()?);
        let versiculo = normalize_number_str(parts.next()?);
        Some(Self {
            sigla,
            capitulo,
            versiculo,
        })
    }

    pub fn display_title(&self) -> String {
        format!(
            "{} {}:{}",
            self.sigla.to_uppercase(),
            self.capitulo,
            self.versiculo
        )
    }
}

#[derive(Debug, Clone)]
pub struct BibleEngine {
    /// Indexed by `(sigla_lowercase, capitulo, versiculo)` -> sorted words
    index: HashMap<(String, String, String), Vec<InterlinearWord>>,
    total_words: usize,
}

impl BibleEngine {
    pub fn load_from_xlsx<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path_ref = path.as_ref();
        let mut workbook: Xlsx<_> = open_workbook(path_ref)
            .with_context(|| format!("Erro ao abrir base bíblica: {}", path_ref.display()))?;

        let sheet_name = workbook
            .sheet_names()
            .first()
            .cloned()
            .context("A planilha bíblica não possui abas")?;

        let range = workbook
            .worksheet_range(&sheet_name)
            .with_context(|| format!("Erro ao ler aba '{sheet_name}'"))?;

        let mut rows = range.rows();
        let headers: Vec<String> = match rows.next() {
            Some(h) => h.iter().map(cell_to_string).collect(),
            None => anyhow::bail!("Planilha bíblica vazia"),
        };

        let col_sigla = find_col(&headers, &["Sigla", "sigla"]).unwrap_or(1);
        let col_cap = find_col(&headers, &["Capítulo", "Capitulo", "capítulo"]).unwrap_or(2);
        let col_ver = find_col(&headers, &["Versículo", "Versiculo", "versículo"]).unwrap_or(3);
        let col_pos = find_col(&headers, &["Posição", "Posicao", "posição"]).unwrap_or(4);
        let col_pal = find_col(&headers, &["Palavra", "palavra"]).unwrap_or(5);
        let col_tra =
            find_col(&headers, &["Transliteração", "Transliteracao", "transliteração"]).unwrap_or(6);

        let mut index: HashMap<(String, String, String), Vec<InterlinearWord>> = HashMap::new();
        let mut total_words = 0usize;

        for row in rows {
            let sigla = row
                .get(col_sigla)
                .map(cell_to_string)
                .unwrap_or_default()
                .to_lowercase();
            let capitulo = row
                .get(col_cap)
                .map(cell_to_string)
                .map(|s| normalize_number_str(&s))
                .unwrap_or_default();
            let versiculo = row
                .get(col_ver)
                .map(cell_to_string)
                .map(|s| normalize_number_str(&s))
                .unwrap_or_default();
            let hebraico = row.get(col_pal).map(cell_to_string).unwrap_or_default();

            if sigla.is_empty() || hebraico.is_empty() {
                continue;
            }

            let posicao = row
                .get(col_pos)
                .map(cell_to_string)
                .and_then(|s| normalize_number_str(&s).parse::<u32>().ok())
                .unwrap_or(0);

            let transliteracao = row.get(col_tra).map(cell_to_string).unwrap_or_default();

            index
                .entry((sigla, capitulo, versiculo))
                .or_default()
                .push(InterlinearWord {
                    posicao,
                    hebraico,
                    transliteracao,
                });
            total_words += 1;
        }

        for words in index.values_mut() {
            words.sort_by_key(|w| w.posicao);
        }

        Ok(Self { index, total_words })
    }

    pub fn search_verse(&self, reference: &VerseReference) -> Vec<InterlinearWord> {
        let key = (
            reference.sigla.to_lowercase(),
            normalize_number_str(&reference.capitulo),
            normalize_number_str(&reference.versiculo),
        );
        self.index.get(&key).cloned().unwrap_or_default()
    }

    pub fn total_words(&self) -> usize {
        self.total_words
    }

    pub fn total_verses(&self) -> usize {
        self.index.len()
    }
}

fn find_col(headers: &[String], candidates: &[&str]) -> Option<usize> {
    headers
        .iter()
        .position(|h| candidates.iter().any(|c| h.eq_ignore_ascii_case(c)))
}

fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(s) => s.trim().to_string(),
        Data::Int(i) => i.to_string(),
        Data::Float(f) => {
            if f.fract() == 0.0 {
                format!("{}", *f as i64)
            } else {
                f.to_string()
            }
        }
        Data::Bool(b) => b.to_string(),
        other => other.to_string().trim().to_string(),
    }
}

fn normalize_number_str(s: &str) -> String {
    let trimmed = s.trim();
    if let Some(stripped) = trimmed.strip_suffix(".0") {
        stripped.to_string()
    } else {
        trimmed.to_string()
    }
}
