use anyhow::{Context, Result};
use calamine::{open_workbook, Data, Reader, Xlsx};
use regex::Regex;
use rust_xlsxwriter::Workbook;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportStats {
    pub input_path: String,
    pub output_path: String,
    pub words_extracted: usize,
}

/// Rust port of `importador.py`: parses `Aleppo.xlsx` and generates `biblia.xlsx`.
pub fn import_aleppo_xlsx<P: AsRef<Path>, Q: AsRef<Path>>(
    input_path: P,
    output_path: Q,
) -> Result<ImportStats> {
    let in_ref = input_path.as_ref();
    let out_ref = output_path.as_ref();

    let mut workbook: Xlsx<_> = open_workbook(in_ref)
        .with_context(|| format!("Erro ao abrir arquivo de entrada: {}", in_ref.display()))?;

    let sheet_name = workbook
        .sheet_names()
        .first()
        .cloned()
        .context("Planilha de entrada sem abas")?;

    let range = workbook
        .worksheet_range(&sheet_name)
        .with_context(|| format!("Erro ao ler aba '{sheet_name}'"))?;

    let tag_re = Regex::new(r"\{\{.*?\}\}")?;
    let trim_chars: &[char] = &['.', ',', ';', ':', '!', '?', '(', ')', '"', '\''];

    let mut out_wb = Workbook::new();
    let ws = out_wb.add_worksheet();

    let headers = [
        "Livro",
        "Sigla",
        "Capítulo",
        "Versículo",
        "Posição",
        "Palavra",
        "Transliteração",
    ];
    for (col, h) in headers.iter().enumerate() {
        ws.write_string(0, col as u16, *h)?;
    }

    let mut out_row: u32 = 1;
    let mut words_extracted: usize = 0;

    for row in range.rows() {
        let col_zero = row.first().map(cell_to_string).unwrap_or_default();
        if !col_zero.contains("[[@Bible:") {
            continue;
        }

        let sigla = col_zero
            .replace("[[@Bible:", "")
            .replace(']', "")
            .trim()
            .to_string();
        let capitulo = row.get(1).map(cell_to_string).unwrap_or_default();
        let versiculo = row.get(3).map(cell_to_string).unwrap_or_default();

        let text_parts: Vec<String> = row
            .iter()
            .skip(5)
            .filter_map(|c| {
                let s = cell_to_string(c);
                if s.is_empty() {
                    None
                } else {
                    Some(s)
                }
            })
            .collect();

        let full_text = text_parts.join(" ");
        let clean_text = tag_re.replace_all(&full_text, "").trim().to_string();

        if clean_text.is_empty() {
            continue;
        }

        let mut pos: u32 = 1;
        for raw_word in clean_text.split_whitespace() {
            let word = raw_word.trim_matches(trim_chars);
            if word.is_empty() {
                continue;
            }

            ws.write_string(out_row, 0, &sigla)?;
            ws.write_string(out_row, 1, &sigla)?;
            ws.write_string(out_row, 2, &capitulo)?;
            ws.write_string(out_row, 3, &versiculo)?;
            ws.write_number(out_row, 4, pos as f64)?;
            ws.write_string(out_row, 5, word)?;
            ws.write_string(out_row, 6, "")?;

            out_row += 1;
            pos += 1;
            words_extracted += 1;
        }
    }

    if words_extracted == 0 {
        anyhow::bail!("Nenhuma palavra extraída. Verifique a estrutura do arquivo.");
    }

    out_wb
        .save(out_ref)
        .with_context(|| format!("Erro ao salvar {}", out_ref.display()))?;

    Ok(ImportStats {
        input_path: in_ref.display().to_string(),
        output_path: out_ref.display().to_string(),
        words_extracted,
    })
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
