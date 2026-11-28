import sys
import pandas as pd
from docx import Document
from PySide6.QtWidgets import (QApplication, QMainWindow, QVBoxLayout, QHBoxLayout, 
                               QWidget, QLineEdit, QPushButton, QLabel, QScrollArea,
                               QMenu, QDialog, QTextEdit, QMessageBox)
from PySide6.QtCore import Qt

# --- MOTOR DE BUSCA INTERLINEAR (O nosso original, focado em Exegese) ---
class MotorDeBusca:
    def __init__(self, caminho_biblia):
        try:
            self.df_biblia = pd.read_excel(caminho_biblia)
        except Exception as e:
            self.df_biblia = None
            print(f"Erro ao carregar base bíblica: {e}")

    def buscar_interlinear_lista(self, sigla, capitulo, versiculo):
        if self.df_biblia is None: return []
        res = self.df_biblia[
            (self.df_biblia['Sigla'].astype(str).str.lower() == sigla.lower()) & 
            (self.df_biblia['Capítulo'].astype(str) == str(capitulo)) & 
            (self.df_biblia['Versículo'].astype(str) == str(versiculo))
        ]
        if res.empty: return []
        res = res.sort_values(by='Posição')
        return [{'hebraico': r['Palavra'], 'transliteracao': r['Transliteração']} for _, r in res.iterrows()]

# --- MOTOR PARA O DICIONÁRIO .DOCX (Com as tags do Logos) ---
class MotorStrongDocx:
    def __init__(self, caminho_docx):
        self.caminho = caminho_docx
        self.conteudo_cache = []
        try:
            doc = Document(self.caminho)
            self.conteudo_cache = [p.text for p in doc.paragraphs if p.text.strip()]
        except Exception as e:
            print(f"Erro ao carregar DOCX: {e}")

    def pesquisar(self, termo):
        if not termo: return "Digite um termo para pesquisar."
        resultados = [p for p in self.conteudo_cache if termo.lower() in p.lower()]
        if not resultados: return f"Nenhuma entrada encontrada para '{termo}'."
        return "\n\n".join(resultados)

# --- JANELA DO DICIONÁRIO STRONG (Visual do Claude) ---
class JanelaStrong(QDialog):
    def __init__(self, motor_strong, termo_inicial="", parent=None):
        super().__init__(parent)
        self.motor = motor_strong
        self.setWindowTitle("Dicionário Strong AMG - Pesquisa")
        self.resize(700, 500)
        
        layout = QVBoxLayout()
        
        self.entrada_busca = QLineEdit()
        self.entrada_busca.setPlaceholderText("Digite a Tag ou Número Strong (ex: H7225)")
        self.entrada_busca.setStyleSheet("""
            QLineEdit { padding: 8px; font-size: 14px; border: 2px solid #bdc3c7; border-radius: 5px; }
            QLineEdit:focus { border: 2px solid #3498db; }
        """)
        self.entrada_busca.returnPressed.connect(self.executar_busca)
        
        self.btn_busca = QPushButton("🔍 Pesquisar no Strong")
        self.btn_busca.setStyleSheet("""
            QPushButton { background-color: #3498db; color: white; padding: 10px; font-size: 14px; font-weight: bold; border: none; border-radius: 5px; }
            QPushButton:hover { background-color: #2980b9; }
        """)
        self.btn_busca.clicked.connect(self.executar_busca)
        
        self.area_texto = QTextEdit()
        self.area_texto.setReadOnly(True)
        self.area_texto.setStyleSheet("QTextEdit { font-size: 14px; line-height: 1.6; padding: 10px; border: 1px solid #bdc3c7; border-radius: 5px; }")
        
        layout.addWidget(self.entrada_busca)
        layout.addWidget(self.btn_busca)
        layout.addWidget(self.area_texto)
        self.setLayout(layout)

        # Se a janela for aberta pelo botão direito, já pesquisa automático
        if termo_inicial:
            self.entrada_busca.setText(termo_inicial)
            self.executar_busca()

    def executar_busca(self):
        termo = self.entrada_busca.text().strip()
        resultado = self.motor.pesquisar(termo)
        self.area_texto.setText(resultado)

# --- WIDGET DA PALAVRA (O nosso original com Cascata e Botão Direito) ---
class PalavraWidget(QWidget):
    def __init__(self, hebraico, transliteracao, callback_abrir_strong):
        super().__init__()
        self.hebraico = hebraico
        self.callback_abrir_strong = callback_abrir_strong
        
        layout = QVBoxLayout()
        layout.setContentsMargins(5, 5, 5, 5)
        layout.setSpacing(2)

        self.btn_hebraico = QPushButton(hebraico)
        self.btn_hebraico.setFlat(True)
        self.btn_hebraico.setStyleSheet("font-size: 26px; font-weight: bold; color: #2c3e50; padding: 5px;")
        self.btn_hebraico.setCursor(Qt.PointingHandCursor)
        self.btn_hebraico.setContextMenuPolicy(Qt.CustomContextMenu)
        self.btn_hebraico.customContextMenuRequested.connect(self.menu_contexto)

        self.lbl_translit = QLabel(transliteracao)
        self.lbl_translit.setStyleSheet("font-size: 13px; color: #7f8c8d;")
        self.lbl_translit.setAlignment(Qt.AlignCenter)
        self.lbl_translit.setVisible(False)

        layout.addWidget(self.btn_hebraico)
        layout.addWidget(self.lbl_translit)
        self.setLayout(layout)

        self.setStyleSheet("""
            QWidget { background-color: white; border: 1px solid #bdc3c7; border-radius: 8px; margin: 2px; }
            QWidget:hover { border: 2px solid #3498db; background-color: #e8f4f8; }
        """)

        self.btn_hebraico.clicked.connect(self.alternar_cascata)

    def alternar_cascata(self):
        self.lbl_translit.setVisible(not self.lbl_translit.isVisible())

    def menu_contexto(self, pos):
        menu = QMenu()
        acao = menu.addAction("🔍 Pesquisar no Dicionário Strong")
        if menu.exec(self.btn_hebraico.mapToGlobal(pos)):
            # Chama a função principal passando a palavra hebraica
            self.callback_abrir_strong(self.hebraico)

# --- JANELA PRINCIPAL (Fundindo as duas lógicas) ---
class MainWindow(QMainWindow):
    def __init__(self):
        super().__init__()
        self.setWindowTitle("Completude - Plataforma de Exegese Bíblica")
        self.resize(1000, 700)
        
        try:
            self.motor_biblia = MotorDeBusca("biblia.xlsx")
            self.motor_strong = MotorStrongDocx("Dicionário Strong AMG.docx")
        except Exception as e:
            QMessageBox.warning(self, "Aviso", f"Erro ao carregar arquivos: {e}")
            self.motor_biblia = None
            self.motor_strong = None

        self.criar_menus()

        central_widget = QWidget()
        self.layout_principal = QVBoxLayout()
        
        self.search_bar = QLineEdit()
        self.search_bar.setPlaceholderText("🔍 Referência Bíblica (ex: Gn 1:1, Gn 1.1 ou Gn 1 1)")
        self.search_bar.returnPressed.connect(self.realizar_pesquisa)
        self.search_bar.setStyleSheet("""
            QLineEdit { padding: 12px; font-size: 16px; border: 2px solid #3498db; border-radius: 8px; }
            QLineEdit:focus { border: 2px solid #2980b9; }
        """)
        
        self.lbl_referencia_titulo = QLabel("Digite uma referência bíblica acima")
        self.lbl_referencia_titulo.setStyleSheet("font-size: 18px; font-weight: bold; color: #2980b9; padding: 10px;")
        self.lbl_referencia_titulo.setAlignment(Qt.AlignCenter)

        self.scroll_area = QScrollArea()
        self.scroll_area.setWidgetResizable(True)
        self.container_palavras = QWidget()
        self.layout_palavras = QHBoxLayout()
        # MANTÉM O HEBRAICO DA DIREITA PARA A ESQUERDA
        self.layout_palavras.setDirection(QHBoxLayout.RightToLeft) 
        self.layout_palavras.setAlignment(Qt.AlignRight | Qt.AlignTop)
        self.container_palavras.setLayout(self.layout_palavras)
        self.scroll_area.setWidget(self.container_palavras)

        self.layout_principal.addWidget(self.search_bar)
        self.layout_principal.addWidget(self.lbl_referencia_titulo)
        self.layout_principal.addWidget(self.scroll_area)
        
        central_widget.setLayout(self.layout_principal)
        self.setCentralWidget(central_widget)
        self.setStyleSheet("QMainWindow { background-color: #f5f6fa; }")

    def criar_menus(self):
        menu_bar = self.menuBar()
        menu_dicionarios = menu_bar.addMenu("📕 Dicionários")
        acao_strong = menu_dicionarios.addAction("Dicionário Strong AMG")
        acao_strong.triggered.connect(lambda: self.abrir_janela_strong(""))

    def abrir_janela_strong(self, termo=""):
        if self.motor_strong:
            self.janela_strong = JanelaStrong(self.motor_strong, termo_inicial=termo, parent=self)
            self.janela_strong.show()
        else:
            QMessageBox.warning(self, "Aviso", "Dicionário Strong não está disponível.")

    def limpar_resultados(self):
        while self.layout_palavras.count():
            item = self.layout_palavras.takeAt(0)
            if item.widget():
                item.widget().deleteLater()

    def realizar_pesquisa(self):
        self.limpar_resultados()
        if not self.motor_biblia: return
        
        texto_busca = self.search_bar.text().strip().replace(":", " ").replace(".", " ")
        try:
            partes = texto_busca.split()
            if len(partes) >= 3:
                sigla, capitulo, versiculo = partes[0], partes[1], partes[2]
                lista_palavras = self.motor_biblia.buscar_interlinear_lista(sigla, capitulo, versiculo)
                
                if lista_palavras:
                    self.lbl_referencia_titulo.setText(f"{sigla.upper()} {capitulo}:{versiculo}")
                    for item in lista_palavras:
                        # Passa a função abrir_janela_strong para o widget
                        widget_palavra = PalavraWidget(item['hebraico'], item['transliteracao'], self.abrir_janela_strong)
                        self.layout_palavras.addWidget(widget_palavra)
                else:
                    self.lbl_referencia_titulo.setText("Versículo não encontrado.")
            else:
                self.lbl_referencia_titulo.setText("Formato inválido. Use: Gn 1:1")
        except Exception as e:
            self.lbl_referencia_titulo.setText(f"Erro na busca: {e}")

if __name__ == "__main__":
    app = QApplication(sys.argv)
    window = MainWindow()
    window.show()
    sys.exit(app.exec())