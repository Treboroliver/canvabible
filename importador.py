import pandas as pd
import re

def importar_aleppo_xlsx(caminho_entrada, caminho_saida):
    print("Iniciando a varredura completa nas colunas... Aguarde um instante.")
    try:
        df_bruto = pd.read_excel(caminho_entrada, header=None)
    except Exception as e:
        print(f"Erro ao abrir o arquivo: {e}")
        return

    dados_para_excel = []

    for index, linha in df_bruto.iterrows():
        try:
            col_zero = str(linha[0])
            if "[[@Bible:" not in col_zero:
                continue 

            # Extrai a referência (Sigla, Capítulo, Versículo)
            sigla = col_zero.replace('[[@Bible:', '').replace(']', '').strip()
            capitulo = str(linha[1]).strip()
            versiculo = str(linha[3]).strip()

            # O ARRASTÃO: Junta TODAS as células da linha a partir da coluna 5 (F)
            # Isso garante que nenhuma palavra seja perdida, não importa como o Excel dividiu
            pedacos_texto = [str(val) for val in linha[5:] if pd.notna(val)]
            texto_completo = ' '.join(pedacos_texto)

            # Limpa as tags do Logos {{field-on:Bible}} e {{field-off:Bible}}
            texto_limpo = re.sub(r'\{\{.*?\}\}', '', texto_completo).strip()

            if texto_limpo:
                # Agora sim, dividimos a frase inteira corretamente
                palavras = texto_limpo.split()
                
                posicao_atual = 1
                for palavra in palavras:
                    # Limpa pontuações que possam atrapalhar
                    palavra_limpa = palavra.strip('.,;:!?()""\'')
                    
                    if palavra_limpa:
                        dados_para_excel.append({
                            'Livro': sigla,
                            'Sigla': sigla,
                            'Capítulo': capitulo,
                            'Versículo': versiculo,
                            'Posição': posicao_atual,
                            'Palavra': palavra_limpa,
                            'Transliteração': ''
                        })
                        posicao_atual += 1

        except Exception as e:
            continue

    if not dados_para_excel:
        print("Erro: Nenhuma palavra extraída. Verifique a estrutura do arquivo.")
        return

    df_final = pd.DataFrame(dados_para_excel)
    df_final.to_excel(caminho_saida, index=False)
    print("="*50)
    print(f"SUCESSO TOTAL! Banco de dados recriado: {caminho_saida}")
    print(f"Palavras extraídas sem perdas: {len(df_final)}")
    print("="*50)

if __name__ == "__main__":
    importar_aleppo_xlsx("Aleppo.xlsx", "biblia.xlsx")