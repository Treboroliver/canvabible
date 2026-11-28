# Completude — Plataforma de Exegese Bíblica

Aplicação desktop em Python (`PySide6`) para consulta bíblica interlinear em hebraico (da direita para a esquerda) integrada ao **Dicionário Strong AMG**.

## Arquivos incluídos

- `Completude.py` — Aplicação principal (interface gráfica e motores de busca).
- `biblia.xlsx` — Base bíblica interlinear carregada pela aplicação.
- `Dicionário Strong AMG.docx` — Base do Dicionário Strong pesquisada pela aplicação.
- `importador.py` — Script utilitário para gerar/recriar `biblia.xlsx` a partir de `Aleppo.xlsx`.
- `Aleppo.xlsx` — Planilha fonte utilizada pelo `importador.py`.
- `requirements.txt` — Dependências Python do projeto.

## Como executar

1. Instale as dependências:

```bash
pip install -r requirements.txt
```

2. Execute a aplicação:

```bash
python Completude.py
```

### (Opcional) Regerar a base `biblia.xlsx`

```bash
python importador.py
```
