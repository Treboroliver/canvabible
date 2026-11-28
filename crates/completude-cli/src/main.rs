use anyhow::{bail, Result};
use clap::{Parser, Subcommand};
use completude_core::{import_aleppo_xlsx, BibleEngine, StrongEngine, VerseReference};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "completude-cli",
    version,
    about = "Completude CLI — Exegese bíblica interlinear e Dicionário Strong em Rust puro"
)]
struct Cli {
    /// Caminho para o arquivo biblia.xlsx
    #[arg(long, default_value = "biblia.xlsx", global = true)]
    biblia: PathBuf,

    /// Caminho para o arquivo do Dicionário Strong (.docx)
    #[arg(long, default_value = "Dicionário Strong AMG.docx", global = true)]
    strong: PathBuf,

    /// Saída em JSON estruturado (ideal para scripts e agentes de IA)
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Busca um versículo interlinear (ex: "Gn 1:1")
    Verse {
        /// Referência bíblica (ex: "Gn 1:1", "Gn 1.1", "Gn 1 1")
        reference: String,
    },
    /// Pesquisa um termo, palavra hebraica ou código Strong (ex: "H7225")
    Strong {
        /// Termo de busca
        query: String,
        /// Número máximo de resultados
        #[arg(short, long, default_value_t = 20)]
        limit: usize,
    },
    /// Importa Aleppo.xlsx e gera biblia.xlsx
    Import {
        /// Planilha fonte (padrão: Aleppo.xlsx)
        #[arg(default_value = "Aleppo.xlsx")]
        input: PathBuf,
        /// Planilha de saída (padrão: biblia.xlsx)
        #[arg(default_value = "biblia.xlsx")]
        output: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Verse { reference } => {
            let parsed = match VerseReference::parse(&reference) {
                Some(r) => r,
                None => bail!("Formato inválido: '{reference}'. Use ex: 'Ge 1:1'"),
            };
            let engine = BibleEngine::load_from_xlsx(&cli.biblia)?;
            let words = engine.search_verse(&parsed);

            if cli.json {
                let payload = serde_json::json!({
                    "reference": parsed,
                    "title": parsed.display_title(),
                    "words": words,
                });
                println!("{}", serde_json::to_string_pretty(&payload)?);
            } else if words.is_empty() {
                println!("Versículo não encontrado: {}", parsed.display_title());
            } else {
                println!("=== {} ({} palavras) ===", parsed.display_title(), words.len());
                for w in &words {
                    if w.transliteracao.is_empty() {
                        println!("{:>2}. {}", w.posicao, w.hebraico);
                    } else {
                        println!("{:>2}. {}  [{}]", w.posicao, w.hebraico, w.transliteracao);
                    }
                }
            }
        }
        Commands::Strong { query, limit } => {
            let engine = StrongEngine::load_from_docx(&cli.strong)?;
            let result = engine.search(&query, limit);

            if cli.json {
                println!("{}", serde_json::to_string_pretty(&result)?);
            } else if result.entries.is_empty() {
                println!("Nenhuma entrada encontrada para '{}'.", result.query);
            } else {
                println!(
                    "=== Strong: '{}' ({} encontradas, exibindo {}) ===",
                    result.query,
                    result.total_matches,
                    result.entries.len()
                );
                if result.used_unpointed_fallback {
                    println!("(Busca automática por consoantes hebraicas sem sinais massoréticos)");
                }
                for entry in &result.entries {
                    println!("\n{entry}");
                }
            }
        }
        Commands::Import { input, output } => {
            let stats = import_aleppo_xlsx(&input, &output)?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&stats)?);
            } else {
                println!(
                    "Sucesso! {} palavras extraídas de {} para {}.",
                    stats.words_extracted, stats.input_path, stats.output_path
                );
            }
        }
    }

    Ok(())
}
