# Especificações técnicas - QuickSpace v1.0

[English](SPEC.en.md) · [普通话](SPEC.cmn.md) · [हिन्दी](SPEC.hi.md) · [Español](SPEC.es.md) · [العربية الفصحى](SPEC.ar.md) · [Français](SPEC.fr.md) · [বাংলা](SPEC.bn.md) · [Português](SPEC.pt.md) · [Bahasa Indonesia](SPEC.id.md) · [اردو](SPEC.ur.md) · [Русский](SPEC.ru.md) · [Deutsch](SPEC.de.md) · [日本語](SPEC.ja.md) · [Naijá](SPEC.pcm.md) · [مصرى](SPEC.arz.md)

[QuickSpace README](../docs/readme/README.pt.md)

## 1. Informações gerais

**Nome:** QuickSpace  
**Versão:** 1.0.0  
**Tipo de produto:** Aplicativo de desktop  
**Sistema operacional:** Windows 11, x64  
**Idioma da interface:** Escolha um dos 15 idiomas na primeira tela do instalador. O inglês é o idioma padrão. Depois, você pode mudar o idioma nas configurações.  
**Licença:** MIT. O texto completo está no arquivo raiz [`LICENSE.txt`](../LICENSE.txt).

QuickSpace é um aplicativo de desktop leve para organizar e acessar rapidamente pastas locais do computador por meio de um iniciador pop-up visual.

O aplicativo permite criar cartões de pasta, atribuir-lhes nomes arbitrários, distribuí-los em categorias e abri-los no Windows Explorer padrão.

QuickSpace não é um gerenciador de arquivos e não substitui o Windows Explorer.

### Princípios básicos

- Minimalismo.
- Alta velocidade.
- Facilidade de uso.
- Interface moderna.
- Baixo consumo de recursos.
- Trabalho totalmente local.
- Não é necessária conexão com a Internet.
- Falta de registro e autorização.
- Segurança dos dados do usuário.
- Possibilidade de maior expansão da funcionalidade.

---

## 2. Pilha de tecnologia

Utilize as seguintes tecnologias:

| Tecnologia | Objetivo |
|---|---|
| Tauri 2.x | A base de um aplicativo de desktop |
| Rust | Back-end e interação com Windows |
| HTML5 | Marcação de interface |
| CSS3 | Estilo de interface |
| Vanilla JavaScript | Lógica do cliente |
| Vite | Ambiente de desenvolvimento e construção de front-end |
| JSON | Armazenamento de dados locais |
| Lucide Icons | Ícones de interface |
| SortableJS | Arraste e solte elementos |
| WebView2 | Exibindo a interface no Windows |

Use versões atuais estáveis e compatíveis de dependências.

Não use a menos que seja necessário:

- React.
- Vue.
- Angular.
- TypeScript.
- Electron.
- UI-estruturas.
- Estruturas CSS.
- Bancos de dados.
- Servidores externos.
- Serviços em nuvem.
- CDN.

Todos os recursos necessários devem ser fornecidos com o aplicativo.

Para integração do sistema, use plugins oficiais do Tauri 2 se forem adequados para a tarefa.

---

## 3. Caso de uso principal

1. O usuário liga o computador.
2. QuickSpace inicia automaticamente com o Windows.
3. O aplicativo é executado em segundo plano e aparece na bandeja do sistema.
4. O usuário pressiona a combinação global Ctrl + Alt + Espaço.
5. A janela QuickSpace aparece na parte superior do aplicativo atual.
6. O usuário seleciona a categoria desejada ou utiliza a busca.
7. O usuário clica em um cartão de pasta.
8. A pasta é aberta no Windows Explorer padrão.
9. QuickSpace é automaticamente oculto.
10. O aplicativo continua sendo executado em segundo plano.

A chamada de um aplicativo não deve depender de qual programa está aberto no momento, com exceção das restrições do sistema Windows.

---

## 4. Janela principal

A janela principal é um iniciador pop-up compacto.

### Requisitos de janela

- Sem estrutura de sistema padrão.
- Sem o cabeçalho padrão do Windows.
- Cantos arredondados.
- A posição padrão é centralizada no monitor ativo.
- Exibição na parte superior das janelas normais do aplicativo.
- Falta de um botão separado na barra de tarefas.
- Capacidade de alterar tamanhos por meio de configurações.
- Suporte a vários monitores.
- Operação correta ao dimensionar o Windows.
- Limitação automática do tamanho da área de trabalho do monitor.
- Esconder-se em vez de encerrar o processo.

Tamanhos padrão:

- Largura: 720 pixels lógicos.
- Altura máxima: 600 pixels lógicos.
- A altura depende da quantidade de conteúdo.
- Quando há um grande número de cartões, aparece a rolagem vertical.

### Estrutura da janela principal

1. Painel superior.
2. Campo de pesquisa.
3. Painel de categorias.
4. Grade de cartões.
5. Painel de informações inferior.

---

## 5. Painel superior

Coloque no painel superior:

- Logotipo do QuickSpace.
- Nome do aplicativo.
- Botão Adicionar pasta.
- Ao lado dele está o botão “Adicionar um atalho” para um programa ou site local do Windows (a partir da versão 1.1).
- Botão de gerenciamento de categoria.
- Botão Configurações.
- Botão Ocultar janela.

Para botões, use ícones Lucide.

Quando você passa o mouse sobre o botão, exibe uma breve dica.

---

## 6. Pesquisa

Coloque o campo de pesquisa sob o painel superior.

Espaço reservado: "Encontrar pasta..."

### Requisitos

- Foco automático ao abrir o launcher.
- Pesquise em tempo real.
- Pesquisa sem distinção entre maiúsculas e minúsculas.
- Pesquise pelo nome do cartão.
- Pesquise por caminho de pasta.
- Pesquise pelo nome da categoria.
- Suporte para alfabeto cirílico e latino.
- Ignore os espaços no início e no final da solicitação.
- Botão Limpar consulta de pesquisa.
- Exibir uma mensagem se não houver resultados.

A pesquisa deve funcionar em todas as categorias, independentemente da guia selecionada.

Limpar uma consulta de pesquisa restaura a categoria selecionada anteriormente.

A busca é realizada apenas entre os cartões salvos, e não em todo o sistema de arquivos do computador.

---

## 7. Categorias

As categorias são projetadas para agrupar cartões.

Guia Sistema:

- Todas.

As categorias personalizadas são criadas de forma independente.

Exemplos de categorias:

- Pessoal.
- Trabalho.
- Desenvolvimento.
- Documentos.
- Projetos.
- Contente.

Não crie categorias e pastas de demonstração na primeira inicialização sem o consentimento do usuário.

### Gerenciamento de categorias

O usuário deve ser capaz de:

- Crie categorias.
- Renomeie categorias.
- Exclua categorias.
- Alterar a cor da categoria.
- Altere a ordem das categorias arrastando e soltando.

As categorias são exibidas em guias horizontais.

As guias de categoria são movidas para as próximas linhas ao longo da largura da janela. Se a altura máxima for atingida, as categorias e os cartões rolam juntos verticalmente.

Categorias aninhadas não são fornecidas na versão 1.0.

Quando você exclui uma categoria, seus cartões não são excluídos, mas são transferidos para o estado “Sem categoria”.

---

## 8. Cartões de pasta

O cartão é o elemento principal da interface.

### Conteúdo do cartão

- Ícone.
- Nome da pasta.
- Cor personalizada.
- Indicador de pasta indisponível, se necessário.

O caminho completo não é exibido constantemente para não sobrecarregar a interface.

Ao passar o mouse sobre um cartão, mostre o caminho completo em uma dica de ferramenta.

### Comportamento

Um clique abre a pasta no Windows Explorer padrão.

Não é necessário clicar duas vezes.

Se uma solicitação para abrir uma pasta for bem-sucedida, o QuickSpace ficará oculto se a configuração correspondente estiver habilitada.

Se houver um erro de abertura, a janela permanecerá visível e uma mensagem clara será exibida.

### Menu de contexto do cartão

Ao clicar com o botão direito, um menu aparece:

- Abra a pasta.
- Copiar caminho.
- Editar.
- Vá para a categoria.
- Remover atalho.

A exclusão de um cartão não deve excluir a pasta real ou seu conteúdo.

### Arraste e solte

Use SortableJS para alterar a ordem dos cartões.

O pedido é salvo automaticamente.

Arrastar e soltar não deve resultar na abertura acidental de uma pasta.

No modo de pesquisa ativa, a reordenação está desabilitada.

---

## 9. Adicionando uma pasta

Forneça três maneiras de adicionar:

1. Através do botão “Adicionar pasta”.
2. Através da inserção manual de caminho.
3. Arrastando uma pasta do Windows Explorer para a janela do QuickSpace.

Para selecionar uma pasta, use a caixa de diálogo padrão do sistema Windows.

Para arrastar e soltar externo, use os recursos apropriados do Tauri, e não apenas arrastar e soltar HTML baseado em navegador.

### Formulário de adição

Campos:

- Título.
- Caminho para a pasta.
- Categoria.
- Cor.
- Ícone.

Botões:

- Selecione uma pasta.
- Salvar.
- Cancelar.

### Comportamento do formulário

Após selecionar uma pasta, substitua automaticamente seu nome real.

O usuário pode alterar o nome do cartão.

O nome do cartão não afeta o nome da pasta real.

Forneça uma prévia do cartão.

Verifique se o caminho está correto e se a pasta existe.

Ao tentar adicionar o mesmo caminho novamente, mostra um aviso, mas permite a criação de um cartão separado quando o usuário confirmar.

Se a pasta estiver localizada em uma unidade ou recurso de rede temporariamente indisponível, permita o salvamento após um aviso.

---

## 10. Editando um cartão

O formulário de edição é semelhante ao formulário de adição.

O usuário pode alterar:

- Título.
- Caminho.
- Categoria.
- Cor.
- Um ícone.

As alterações são salvas localmente.

Ao editar um cartão, os arquivos e pastas reais não são alterados.

---

## 11. Ícones e cores

Use ícones Lucide.

Forneça um conjunto de ícones:

- Folder.
- Folder Open.
- File Text.
- Download.
- Image.
- Camera.
- Video.
- Music.
- Code.
- Briefcase.
- Archive.
- Book.
- Graduation Cap.
- Star.
- Heart.
- Hard Drive.
- Globe.
- Terminal.
- Settings.
- Package.

Ao adicionar e editar pastas e atalhos, mostre todos os 20 ícones em uma grade. Cada ícone possui um rótulo de acessibilidade e uma dica de ferramenta instantânea.

A paleta geral de cartões e categorias inclui as seguintes cores básicas:

- Amarelo.
- Laranja.
- Vermelho.
- Rosa.
- Violeta.
- Azul.
- Azul-claro.
- Verde.
- Marrom.
- Cinza.

Complete o conjunto com limão, âmbar, coral, bordô, framboesa, lilás, índigo, turquesa, menta, esmeralda, oliva, lima, areia e grafite. Nos formulários, escolha uma cor dessas 24 amostras. Ao editar, uma cor personalizada salva anteriormente é salva até que uma nova seja selecionada.

O ícone padrão é Pasta.

A cor padrão é ouro neutro.

---

## 12. Modos de exibição

Fornece três modos.

### Azulejo

- Ícones grandes.
- O nome está abaixo do ícone.
- Grade adaptativa.
- Modo padrão.

### Compacto

- Ícones pequenos.
- O nome está à direita do ícone.
- Aumento do número de cartas na tela.

### Lista

- Ícone.
- Título.
- Caminho para a pasta.
- Um cartão por linha.

O modo selecionado é salvo entre as inicializações do aplicativo.

---

## 13. Teclas de atalho globais

Combinação padrão:

Ctrl + Alt + Space.

A combinação deve funcionar globalmente através do mecanismo de registro de teclas de atalho do sistema.

Clicar novamente oculta a janela.

Fornece alteração da combinação global nas configurações.

Se houver conflito com outro programa, mostre uma mensagem e sugira a escolha de uma combinação diferente.

Não desative permanentemente a combinação de trabalho anterior até que a nova seja registrada com sucesso.

### Teclas de atalho locais

| Combinação | Ação |
|---|---|
| Esc | Fechar um menu, caixa de diálogo ou ocultar uma janela |
| Enter | Abra o cartão selecionado |
| Setas | Navegação entre cartões |
| Ctrl + N | Adicionar pasta |
| Ctrl + F | Concentre-se no campo de pesquisa |
| Ctrl + 1–9 | Alternar categorias |
| Ctrl + , | Abrir configurações |
| Tab | Alternando elementos da interface |

As teclas de atalho não devem interferir na entrada de texto nos formulários.

---

## 14. Bandeja do sistema

O aplicativo deve ter seu próprio ícone na bandeja do sistema do Windows.

Um clique no ícone mostra ou oculta a janela principal.

Menu de contexto:

- Abra o QuickSpace.
- Adicione uma pasta.
- Configurações.
- Execute com Windows.
- Saída.

Somente o comando Exit desliga completamente o aplicativo.

Fornece proteção contra a execução de várias instâncias do QuickSpace.

Ao reiniciar o aplicativo, ative uma instância existente.

---

## 15. Comportamento da janela

QuickSpace deve suportar:

- Ocultar depois de abrir uma pasta.
- Oculte quando o foco for perdido.
- Ocultar por Esc.
- Escondendo-se pressionando a combinação global novamente.
- Restauração quando chamado da bandeja.
- Foco automático na pesquisa.
- Limpando a consulta de pesquisa ao reabrir.

Quando a caixa de diálogo do sistema para selecionar uma pasta, editar um cartão ou alterar configurações estiver aberta, a ocultação automática quando o foco for perdido deverá ser temporariamente desativada.

Posição da janela:

- Centralizado no monitor ativo.
- Na parte superior do monitor ativo.
- Ao lado do cursor do mouse.

A janela não deve ultrapassar a área de trabalho disponível da tela.

---

## 16. Configurações do aplicativo

As configurações estão divididas em vários grupos.

### Geral

- Funciona com Windows.
- Execute em modo furtivo.
- Ocultar depois de abrir uma pasta.
- Oculte quando o foco for perdido.
- Lembre-se da última categoria selecionada.
- Confirme a exclusão dos cartões.

### Aparência

- Tema leve.
- Tema sombrio.
- Tema do sistema.
- Modo de exibição do cartão.
- Largura da janela.
- Altura máxima da janela.
- Posição da janela.
- Opacidade do fundo da janela.

A configuração de opacidade não deve prejudicar a legibilidade do texto. Se a transparência da janela do sistema não estiver disponível, use um fundo opaco sem erros.

### Teclas de atalho

- Mudando a combinação global.
- Restaurando a combinação padrão.
- Ajuda em combinações locais.

### Dados

- Configuração de exportação.
- Configuração de importação.
- Abra a pasta de armazenamento de configurações.
- Redefina as configurações do aplicativo.

### Sobre o programa

- Nome do aplicativo.
- Versão atual.
- Breve descrição.

Não adicione informações de autor, licença ou links fictícios para um site inexistente.

---

## 17. Favoritos

Fornece a capacidade de marcar um cartão como favorito.

Para cartões favoritos, use uma guia separada do sistema “Favoritos”. Por padrão, a guia está oculta. Na seção de configurações “Dados”, você pode habilitá-lo marcando a caixa de seleção “Mostrar guia Favoritos”. Quando você oculta a guia, as marcas do cartão são salvas.

O cartão continua a pertencer à sua categoria principal.

Adicionar aos favoritos não cria um cartão duplicado.

---

## 18. Pastas recentes

Forneça uma guia de sistema “Recente” separada. Quando você inicia pela primeira vez, a gravação do histórico é desativada e a guia fica oculta. A caixa de seleção “Salvar histórico de abertura” permite gravar o histórico e exibir a guia independente de “Favoritos”.

Mostrar pastas recentes abertas via QuickSpace.

A quantidade máxima é 10.

Classificação - do aberto mais recentemente ao mais antigo.

Não rastreie a atividade do usuário no Windows Explorer ou em outros programas.

Fornece desabilitar o histórico e limpá-lo.

---

## 19. Verificando a disponibilidade da pasta

A aplicação deve suportar:

- Discos locais.
- Unidades externas.
- Unidades USB.
- Pastas de rede.
- Caminhos UNC.
- Pastas com espaços e cirílico no nome.

Se a pasta não estiver disponível:

- O cartão não é excluído.
- O cartão é exibido com um indicador indisponível.
- Ao tentar abri-lo, uma mensagem é exibida.
- O usuário pode alterar o caminho.

As verificações de acessibilidade não devem bloquear a interface.

Não verifique continuamente o sistema de arquivos.

Verifique os caminhos de forma assíncrona quando necessário, limitando a simultaneidade de verificações.

Um recurso de rede indisponível não deve causar o congelamento do inicializador.

---

## 20. Armazenamento de dados

Todos os dados são armazenados localmente no formato JSON.

Use o diretório de dados do aplicativo do sistema obtido por meio da API Tauri Path.

Não armazene as configurações do usuário no diretório de instalação do programa.

Estrutura sugerida:

```text
QuickSpace/
├── config.json
└── config.backup.json
```

O arquivo config.json contém:

- Versão do esquema de dados.
- Configurações do aplicativo.
- Categorias.
- Cartões de pasta.
- Ordem dos elementos.
- Favoritos.
- Histórico de uso.

### Exemplo de estrutura JSON

```json
{
  "schemaVersion": 1,
  "settings": {
    "theme": "system",
    "language": "en",
    "globalShortcut": "Ctrl+Alt+Space",
    "autostart": false,
    "startMinimized": true,
    "hideAfterOpen": true,
    "hideOnBlur": true,
    "rememberCategory": true,
    "confirmDelete": true,
    "showRecent": false,
    "showFavorites": false,
    "viewMode": "grid",
    "windowWidth": 720,
    "windowMaxHeight": 600,
    "windowPosition": "center",
    "backgroundOpacity": 100,
    "lastCategoryId": null
  },
  "categories": [
    {
      "id": "category-uuid",
      "name": "Разработка",
      "color": "#82A9F3",
      "order": 0
    }
  ],
  "folders": [
    {
      "id": "folder-uuid",
      "name": "Мои проекты",
      "path": "D:\\Projects",
      "categoryId": "category-uuid",
      "icon": "folder",
      "color": "#DCB264",
      "order": 0,
      "favorite": false,
      "createdAt": "2026-01-01T12:00:00Z",
      "updatedAt": "2026-01-01T12:00:00Z",
      "lastOpenedAt": null
    }
  ]
}
```

Use UUID para identificadores.

Para cartões sem categoria, use categoryId com o valor null.

As categorias do sistema não são armazenadas como categorias normais de usuário.

O histórico de pastas recentes é gerado com base em lastOpenedAt.

Os dados fornecidos são um exemplo da estrutura e não o conteúdo da configuração quando lançada pela primeira vez.

### Requisitos para salvar

- Salvamento automático após alterações.
- Gravação de arquivo seguro atômico ou equivalente.
- Proteção contra gravação simultânea.
- Uma cópia de backup da última configuração correta.
- Validação de dados no carregamento.
- Restaurar a partir de um backup se o arquivo principal estiver danificado.
- Suporte para futuras migrações de esquema de dados.

Não substitua os dados danificados do usuário sem criar uma cópia de backup.

---

## 21. Importação e exportação

O usuário pode exportar a configuração para um arquivo JSON por meio da caixa de diálogo de salvamento do sistema.

A importação é realizada através da caixa de diálogo de seleção de arquivos do sistema.

Antes da importação:

1. Verifique o formato do arquivo.
2. Verifique a versão esquemática.
3. Verifique a exatidão da estrutura.
4. Crie uma cópia de backup da configuração atual.
5. Solicite confirmação de substituição de dados.

Se a importação falhar, a configuração atual deverá permanecer inalterada.

A mesclagem de múltiplas configurações não é necessária na versão 1.0.

---

Em Configurações → Dados, escolha «Limpar coleção…» e confirme. O QuickSpace salva um JSON completo na subpasta `exports` da pasta de configuração antes de remover cartões e categorias. Se a exportação falhar, a coleção é preservada. Use «Importar JSON…» para restaurá-la.

## 22. Design de interface

Estilo visual:

- Minimalismo moderno.
- Elementos de design fluentes.
- Facilidade visual do Spotlight.
- Tipografia elegante.
- Hierarquia visual simples.
- Ausência de elementos decorativos sem finalidade funcional.

### Requisitos Básicos

- Filetes de elemento: 8–12 px.
- Arredondamento da janela principal: cerca de 16 px.
- Sistema de recuo unificado.
- Sombras suaves.
- Paleta de cores neutras.
- Indicar claramente quando o ponteiro estiver sobre um controle.
- Estados de foco visíveis.
- Animações suaves com duração de 100 a 180 ms.
- Suporte para configurações do sistema para redução de animações.

### Fonte

Use a pilha do sistema:

```css
font-family: "Segoe UI Variable", "Segoe UI", sans-serif;
```

### Temas de cores

Luz:

- Antecedentes: #F7F8FA.
- Cartões: #FFFFFF.
- Texto principal: #202124.
- Texto secundário: #6B7280.
- Fronteiras: #E5E7EB.
- Acento: #6366F1.

Escuro:

- Antecedentes: #18181B.
- Cartões: #242428.
- Texto principal: #F4F4F5.
- Texto secundário: #A1A1AA.
- Fronteiras: #34343A.
- Acento: #818CF8.

Adicione todas as cores primárias, tamanhos e preenchimentos às propriedades personalizadas CSS.

Não use imagens e emojis em vez de ícones da interface do sistema.

---

## 23. Arquitetura do projeto

Divida a aplicação em módulos lógicos independentes.

O front-end é responsável por:

- Exibição de interface.
- Formulários.
- Procurar.
- Filtração.
- Navegação.
- Menus de contexto.
- Gerenciamento de estado da interface.

O back-end é responsável por:

- Trabalhando com o sistema de arquivos.
- Abrindo pastas.
- Verificando os caminhos.
- Configuração de leitura e gravação.
- Validação de dados.
- Teclas de atalho globais.
- Bandeja do sistema.
- Início automático.
- Gerenciamento de janelas.

O back-end é a fonte do estado salvo confiável.

Não crie vários mecanismos independentes para armazenar os mesmos dados.

### Estrutura proposta do projeto

```text
quickspace/
├── src/
│   ├── index.html
│   ├── main.js
│   ├── assets/
│   │   ├── icons/
│   │   └── logo.svg
│   ├── styles/
│   │   ├── variables.css
│   │   ├── reset.css
│   │   ├── base.css
│   │   ├── layout.css
│   │   ├── components.css
│   │   └── themes.css
│   └── js/
│       ├── app.js
│       ├── state.js
│       ├── api.js
│       ├── folders.js
│       ├── categories.js
│       ├── search.js
│       ├── settings.js
│       ├── shortcuts.js
│       ├── context-menu.js
│       ├── drag-drop.js
│       ├── dialogs.js
│       ├── notifications.js
│       └── utils.js
├── src-tauri/
│   ├── capabilities/
│   ├── icons/
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── commands.rs
│   │   ├── config.rs
│   │   ├── models.rs
│   │   ├── folders.rs
│   │   ├── tray.rs
│   │   ├── shortcuts.rs
│   │   └── window.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
├── tests/
├── docs/
├── package.json
├── vite.config.js
├── README.md
├── CHANGELOG.md
└── .gitignore
```

A estrutura é recomendada. Poderá ser ajustado caso haja justificativa técnica.

Não crie módulos vazios que não sejam usados.

---

## 24. Backend API

Fornece um conjunto limitado de comandos Tauri digitados.

Comandos de exemplo:

- get_config
- create_folder
- update_folder
- delete_folder
- reorder_folders
- create_category
- update_category
- delete_category
- reorder_categories
- open_folder
- check_folder_exists
- toggle_favorite
- clear_recent
- update_settings
- import_config
- export_config
- reset_settings
- register_global_shortcut
- show_launcher
- hide_launcher
- quit_app

Os nomes dos comandos podem ser ajustados durante o desenvolvimento.

Todos os comandos devem retornar um resultado previsível ou um erro estruturado.

Valide os dados de entrada no lado Rust.

Não confie nos dados apenas porque vêm do frontend local.

---

## 25. Segurança

O QuickSpace não deve:

- Exclua pastas reais.
- Renomeie pastas reais.
- Mova arquivos.
- Altere o conteúdo dos arquivos do usuário.
- Envie dados do usuário para a Internet.
- Colete telemetria.
- Execute comandos arbitrários do sistema operacional.
- Solicite direitos de administrador desnecessariamente.

Abra pastas por meio de uma API de sistema segura ou de um mecanismo Tauri limitado adequado.

Não crie comandos shell concatenando a entrada do usuário.

Não use eval.

Não insira nomes e caminhos personalizados em HTML sem um processamento seguro.

Para recursos Tauri, use as permissões mínimas necessárias.

Configure a política de segurança de conteúdo.

Não carregue páginas da web remotas na janela principal do aplicativo.

---

## 26. Desempenho

O aplicativo deve permanecer responsivo quando houver centenas de cartões.

Indicadores alvo:

- Aparência de um iniciador já em execução: até 200 ms.
- Resposta de pesquisa: até 50 ms com 500 cartões.
- Nenhuma carga de fundo constante no processador.
- Sem bloqueio de operações do sistema de arquivos na UI.
- Não há atrasos perceptíveis ao mudar de categoria.
- Consumo mínimo de RAM levando em consideração WebView2.

As métricas são metas de otimização, não valores garantidos.

Os indicadores reais devem ser medidos na fase de teste.

---

## 27. Tratamento de erros

Providencie para lidar com as seguintes situações:

- A pasta não existe.
- O disco está desconectado.
- O recurso de rede não está disponível.
- Sem direitos de acesso.
- Falha ao abrir o Explorador de Arquivos.
- Falha ao salvar a configuração.
- O arquivo JSON está corrompido.
- Importação incorreta.
- Conflito global de teclas de atalho.
- Falha ao ativar a execução automática.
- Erro de inicialização do aplicativo.

Para erros não críticos, use pequenas notificações dentro da interface.

Para erros críticos, use mensagens de diálogo claras.

Não mostre exceções não tratadas ou rastros técnicos ao usuário em vez de uma mensagem clara.

---

## 28. Primeiro lançamento

Quando iniciado pela primeira vez, exibe uma interface vazia.

Mensagem principal:

"Suas pastas favoritas estão sempre à mão."

Texto adicional:

"Adicione a primeira pasta para acessá-la rapidamente."

Botão:

"Adicionar pasta".

Mostre também uma dica de ferramenta com uma tecla de atalho global.

Sugira ativar a execução automática junto com o Windows.

Não habilite a execução automática sem o consentimento do usuário.

Não crie caminhos de demonstração para pastas inexistentes.

---

## 29. Montagem e distribuição

Preparar:

- Modo de desenvolvimento.
- Montagem de produção.
- Instalador para Windows x64.
- Ícone do aplicativo.
- Ícone da bandeja do sistema.
- Instruções de instalação.
- Instruções de automontagem.

Use recursos de montagem padrão do Tauri.

O formato de instalação preferido é NSIS EXE.

Considere a presença do Microsoft Edge WebView2 Runtime.

O aplicativo após a instalação deve funcionar sem Node.js, Rust e ambiente de desenvolvimento.

Não requer conexão com a Internet para uso normal.

Não adicione atualizações automáticas na primeira versão.

Não trate o pedido como assinado por um certificado digital se não houver assinatura real.

---

## 30. Teste

Verifique os seguintes cenários:

- Primeiro lançamento.
- Reinicie o aplicativo.
- Criando um cartão.
- Editando um cartão.
- Removendo um cartão.
- Criando e excluindo uma categoria.
- Arraste e solte cartões.
- Arraste uma pasta do Explorer.
- Pesquise por nome e caminho.
- Abrindo uma pasta local.
- Abrindo uma pasta com cirílico a caminho.
- Abrindo uma pasta com espaços no caminho.
- Trabalhando com uma unidade externa.
- Trabalhando com uma pasta de rede inacessível.
- Operação global de teclas de atalho.
- Conflito de teclas de atalho.
- Operação da bandeja do sistema.
- Início automático.
- Oculte uma janela quando o foco for perdido.
- Operação da caixa de diálogo de seleção de pasta do sistema.
- Salvando as configurações após reiniciar.
- Alternar o tema da interface.
- Importação e exportação.
- Restaurando uma configuração danificada.
- Trabalhe em vários monitores.
- Dimensionamento do Windows em 100%, 125%, 150% e 200%.
- Trabalhando com 500 cartões.
- Instalando e desinstalando um aplicativo.

Adicione testes automáticos para modelos de dados, validação, migrações, salvamento de configuração e operações básicas de cartão.

Os cenários do sistema que requerem Windows real devem ser verificados separadamente.

---

## Atalhos para programas e sites na versão 1.1

O formulário Adicionar atalho aceita o caminho completo para o EXE local ou um endereço HTTP/HTTPS. O botão “Selecionar EXE...” abre uma caixa de diálogo do sistema. Ao clicar em um cartão salvo, o QuickSpace inicia o EXE sem argumentos ou passa o endereço para o navegador padrão. Selecionar um arquivo, salvar, verificar a disponibilidade e importar não acionam o alvo por si só. Os atalhos suportam edição, categorias, pesquisa, favoritos e histórico, assim como as pastas.

O campo `kind` no elemento `folders` aceita `folder`, `program` ou `website`. A ausência de campo indica uma pasta com o formato anterior. Para um site, o campo `path` armazena o endereço completo junto com os parâmetros e um fragmento.

## 31. Limitações da versão 1.0

Não implemente na primeira versão:

- Sincronização em nuvem.
- Cadastro de usuário.
- Inicie programas arbitrários.
- Abrindo sites.
- Abrindo arquivos individuais.
- Espaços de trabalho de vários recursos.
- Categorias aninhadas.
- Um gerenciador de arquivos completo.
- Integração no menu de contexto do Explorer.
- Pesquise todo o sistema de arquivos.
- Plug-ins.
- Atualização automática.
- Telemetria.
- Inteligência artificial.

A arquitetura deve permitir que esses recursos sejam adicionados posteriormente, sem retrabalhar completamente o aplicativo.

---

## 32. Estágios de desenvolvimento

### Estágio 1. Inicialização

- Crie o projeto Tauri 2.
- Configure o Vite e o Vanilla JavaScript.
- Prepare a estrutura do projeto.
- Configure a compilação.
- Verifique o lançamento do aplicativo.

### Etapa 2. Integração do sistema

- Crie uma janela pop-up.
- Implemente uma bandeja do sistema.
- Registre uma tecla de atalho global.
- Implemente mostrar e ocultar a janela.
- Implemente a abertura de pastas.
- Adicione proteção contra múltiplas instâncias.

### Etapa 3. Modelo de dados

- Crie modelos Rust.
- Implemente o armazenamento JSON.
- Adicione validação.
- Implementar backup.
- Prepare um mecanismo de migração.

### Etapa 4. Interface principal

- Painel superior.
- Procurar.
- Categorias.
- Grade de cartões.
- Estados vazios.
- Notificações.

### Etapa 5. Gerenciamento de cartões

- Adição.
- Edição.
- Excluir.
- Menu de contexto.
- Selecione ícones e cores.
- Arraste e solte.

### Etapa 6. Recursos adicionais

- Favoritos.
- Recente.
- Modos de exibição.
- Verificando a disponibilidade da pasta.
- Navegação pelo teclado.

### Etapa 7. Configurações

- Temas da interface.
- Início automático.
- Comportamento da janela.
- Teclas de atalho.
- Importação e exportação.

### Etapa 8. Conclusão

- Testando.
- Correções de bugs.
- Otimização.
- Documentação.
- Montagem do instalador.

Cada etapa deve terminar em um estado funcional do projeto.

---

## 33. Critérios de prontidão

QuickSpace 1.0 é considerado pronto se:

- O aplicativo está instalado no Windows 11.
- O aplicativo é executado sem um ambiente de desenvolvimento.
- O iniciador é chamado pela tecla de atalho global.
- A bandeja do sistema funciona corretamente.
- Os cartões são criados, editados e excluídos.
- As categorias funcionam corretamente.
- Pastas abertas no Explorer padrão.
- A pesquisa funciona sem atrasos perceptíveis.
- As configurações são salvas entre as execuções.
- A execução automática funciona depois de ativada pelo usuário.
- A importação e a exportação funcionam corretamente.
- Pastas inacessíveis não causam travamentos.
- O aplicativo funciona sem Internet.
- Os arquivos e pastas reais do usuário não são alterados.
- Não há erros críticos conhecidos.
- Documentação e instalador preparados.

---

## 34. Instruções do Códice

Você é um desenvolvedor experiente de aplicativos de desktop especializado em Tauri 2, Rust, JavaScript e Windows.

É necessário desenvolver a aplicação QuickSpace de acordo com esta especificação técnica.

Antes da implementação:

1. Estude os termos de referência na íntegra.
2. Verifique o conteúdo do projeto existente.
3. Verifique as ferramentas e dependências instaladas.
4. Identifique possíveis limitações técnicas.
5. Prepare um plano de implementação coerente.
6. Registre as decisões arquitetônicas na documentação.

Durante o desenvolvimento:

- Siga os princípios de KISS, DRY e YAGNI.
- Use uma arquitetura modular simples.
- Não complique seu código desnecessariamente.
- Não adicione funcionalidades que não estejam nas especificações técnicas.
- Use nomes claros para variáveis ​​e funções.
- Compartilhe a responsabilidade dos módulos.
- Verifique a compatibilidade de dependências.
- Use a documentação oficial do Tauri 2.
- Não use APIs Tauri 1 desatualizadas.
- Não substitua a funcionalidade de trabalho por stubs.
- Não esconda erros de construção e teste.
- Não altere os arquivos de usuário existentes, a menos que seja necessário.
- Não execute comandos destrutivos.
- Após cada estágio, execute as verificações disponíveis.
- Atualize a documentação à medida que o desenvolvimento avança.

Crie os seguintes documentos:

- [README.md](../docs/readme/README.pt.md) - descrição, instalação, lançamento e montagem.
- [CHANGELOG.md](CHANGELOG.pt.md) — histórico de alterações.
- [docs/SPEC.md](../docs/translations/SPEC.pt.md)—especificação técnica.
- [docs/ARCHITECTURE.md](../docs/translations/ARCHITECTURE.pt.md)—arquitetura do aplicativo.
- [docs/ROADMAP.md](../docs/translations/ROADMAP.pt.md) — estágios de desenvolvimento.
- [docs/TESTING.md](../docs/translations/TESTING.pt.md) — cenários e resultados de teste.
- [AGENTS.md](AGENTS.pt.md) — instruções permanentes para agentes de codificação.

Se o requisito não puder ser implementado pelos meios escolhidos, descreva o motivo e ofereça uma alternativa. Não altere requisitos essenciais sem aprovação.

Não afirme que testes ou compilações foram bem-sucedidos se não foram realmente executados.

Comece analisando os termos de referência e preparando um plano. Em seguida, prossiga para a implementação da primeira etapa.
