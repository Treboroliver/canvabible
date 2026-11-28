# Completude — Plataforma de Exegese Bíblica (Rust Nativo)

Aplicação desktop **100% em Rust puro**, acelerada por GPU (`iced` + `wgpu` + `cosmic-text`) e acompanhada de CLI nativa (`completude-cli`), inspirada na arquitetura local-first do ecossistema ArtCraft.

## Arquitetura do Workspace

- `crates/completude-core` — Motor compartilhado em Rust puro:
  - Leitura rápida de `biblia.xlsx` (`calamine`) com indexação em memória.
  - Leitura direta de `Dicionário Strong AMG.docx` (`zip` + `quick-xml`) com busca por texto e fallback automático sem sinais massoréticos/niqqud para palavras hebraicas.
  - Importador de `Aleppo.xlsx` → `biblia.xlsx` (`calamine` + `rust_xlsxwriter`).
- `crates/completude-gui` (`completude`) — Interface gráfica nativa acelerada por GPU:
  - Renderização de hebraico bíblico da direita para a esquerda (RTL) com suporte completo a niqqud e sinais massoréticos via `cosmic-text`.
  - Clique esquerdo na palavra para expandir a transliteração; clique direito para pesquisar direto no Dicionário Strong AMG.
  - Painel lateral integrado do Dicionário Strong e alternância entre tema escuro e claro.
- `crates/completude-cli` (`completude-cli`) — Binário CLI complementar com suporte a `--json` para automação e agentes de IA.

## Como compilar e executar

Pré-requisito: [Rust / Cargo](https://rustup.rs/).

```bash
cargo build --release
```

### Executar o aplicativo desktop (GUI)

```bash
cargo run --release --bin completude
```

### Usar a CLI (`completude-cli`)

```bash
# Buscar versículo interlinear
cargo run --release --bin completude-cli -- verse "Gn 1:1"

# Saída estruturada em JSON
cargo run --release --bin completude-cli -- --json verse "Gn 1:1"

# Pesquisar no Dicionário Strong AMG
cargo run --release --bin completude-cli -- strong "H7225"

# Regerar biblia.xlsx a partir de Aleppo.xlsx
cargo run --release --bin completude-cli -- import Aleppo.xlsx biblia.xlsx
```

## Arquivos de dados

- `biblia.xlsx` — Base bíblica interlinear.
- `Dicionário Strong AMG.docx` — Base do Dicionário Strong.
- `Aleppo.xlsx` — Planilha fonte para o comando `import`.
