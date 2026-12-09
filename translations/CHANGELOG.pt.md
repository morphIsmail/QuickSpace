# Histórico de mudanças

[English](CHANGELOG.en.md) · [普通话](CHANGELOG.cmn.md) · [हिन्दी](CHANGELOG.hi.md) · [Español](CHANGELOG.es.md) · [العربية الفصحى](CHANGELOG.ar.md) · [Français](CHANGELOG.fr.md) · [বাংলা](CHANGELOG.bn.md) · [Português](CHANGELOG.pt.md) · [Bahasa Indonesia](CHANGELOG.id.md) · [اردو](CHANGELOG.ur.md) · [Русский](CHANGELOG.ru.md) · [Deutsch](CHANGELOG.de.md) · [日本語](CHANGELOG.ja.md) · [Naijá](CHANGELOG.pcm.md) · [مصرى](CHANGELOG.arz.md)

[QuickSpace README](../docs/readme/README.pt.md)

## 1.2.0 · 2026-12-09

Escolha um dos 15 idiomas na primeira tela do instalador. O inglês é o idioma padrão. Depois, você pode mudar o idioma nas configurações.

## Limpar a coleção

- Em Configurações → Dados, escolha «Limpar coleção…» e confirme. O QuickSpace salva um JSON completo na subpasta `exports` da pasta de configuração antes de remover cartões e categorias. Se a exportação falhar, a coleção é preservada. Use «Importar JSON…» para restaurá-la.

## 1.1.3

- As guias de categoria são movidas para as próximas linhas ao longo da largura da janela. Quando a altura máxima é atingida, a lista rola verticalmente junto com os cartões.
## 1.1.2

- Nos formulários de pastas e atalhos, todos os 20 ícones ficam visíveis ao mesmo tempo. O ícone e a cor selecionados são exibidos na visualização. Cartões e categorias usam um único conjunto de 24 cores pré-fabricadas.
## 1.1.1

- Clicar com o botão direito nos botões de plano de fundo e inicializador não abre mais o menu do navegador. Um menu de ação com atalho está disponível nos cartões e comandos de edição padrão estão disponíveis nos campos de texto.

## 1.1.0

- Além de adicionar uma pasta, agora existe um botão “Adicionar atalho” para programas e sites locais do Windows. Esses cartões suportam categorias, favoritos, histórico e transferência de coleção via JSON.
## 1.0.2

- Na seção “Dados”, você pode ativar separadamente a guia “Favoritos”. No novo perfil, ambas as guias do sistema ficam ocultas e o histórico de abertura está desativado. Ao atualizar, a configuração do histórico salvo é usada.

## 1.0.1

- O botão “Abrir pasta no Explorer” e o comando único de abertura de diretório associado foram removidos do painel superior.
## 1.0.0 - 8 de dezembro de 2026

### Etapa 8: construir para distribuição

- Escalas nativas do Windows testadas de 100%, 125%, 150% e 200% em um monitor físico. A janela mantém sua posição no centro da área de trabalho, a pesquisa e as configurações estão disponíveis em todas as quatro escalas.
- Um instalador NSIS em russo para Windows x64 com um pacote WebView2 independente foi compilado. Adicionadas instruções de instalação, remoção e montagem.
- A pesquisa e a troca de guias em grandes coleções foram aceleradas. As strings de pesquisa são preparadas quando a configuração é carregada e os cartões reutilizam seus nós DOM.
- Corrigida inicialização com cadastro desatualizado do ambiente do sistema WebView2. O Autorun lida corretamente com um perfil limpo do Windows e registra o usuário atual. Quando você desinstala um aplicativo, o Windows limpa seu comando de inicialização.

### Etapa 7. Configurações e integração com Windows

- Cinco seções de configurações foram adicionadas. O tema, a geometria da janela, a opacidade do plano de fundo, o comportamento de abertura e foco, a última guia e a combinação global são preservados. Se houver conflito de registro, a combinação anterior continua funcionando.
- A primeira inicialização solicita que você habilite a execução automática. Na bandeja você pode abrir o formulário de adição, acessar as configurações e alternar o lançamento junto com o Windows.
- Exportar e importar caixas de diálogo do sistema. Antes da substituição, o aplicativo verifica os dados e cria uma cópia de backup. A redefinição das configurações salva categorias, cartões e histórico.

### Etapa 6. Favoritos, histórico e navegação

- Adicionadas guias "Favoritos" e "Recentes". O histórico armazena até dez atalhos abertos com sucesso. Você pode desligar a gravação e limpar o histórico salvo.
- Bloco, modo compacto e lista com caminhos estão disponíveis nas configurações. O modo de exibição é restaurado após a inicialização.
- Os cartões visíveis recebem um indicador de indisponibilidade após uma verificação de antecedentes. As setas movem o foco pela grade real, os atalhos locais abrem pesquisas, categorias, adicionam formulários e configurações.

### Etapa 5. Gerenciamento de cartões

- Adicionando um atalho da caixa de diálogo do sistema, usando o caminho inserido e arrastando-o do Explorer. O formulário oferece nome de pasta, seleção de categoria, 20 ícones, paleta e cor personalizada com visualização.
- O menu de contexto permite abrir um diretório, copiar um caminho, alterar um cartão, movê-lo para uma categoria ou excluir um atalho. O repositório distingue entre um caminho duplicado, um diretório inacessível e um arquivo normal.
- A ordem das cartas é mantida após arrastar. A classificação dentro de uma categoria preserva as posições dos cartões restantes na coleção geral.

### Etapa 4. Interface principal

- Adicionada pesquisa por nome de pasta, caminho e categoria, guias com rótulos coloridos e uma grade de cartões. Limpar a pesquisa restaura a guia selecionada.
- No editor de categorias você pode alterar o nome, a cor e a ordem das guias. Após excluir uma categoria, seus atalhos permanecem na coleção.
- O cartão abre o diretório salvo no Explorer. Se o caminho não estiver disponível, a janela exibirá uma mensagem. A altura da janela se ajusta ao conteúdo em até 600 pixels lógicos e a longa grade rola.

### Etapa 3. Modelo de dados

- Adicionados modelos de configurações, categorias e cartões de esquema v1, verificando UUID, conexões, ordem e valores. O carregamento de cartões salvos não requer acesso às unidades e pastas de rede especificadas em seus caminhos.
- Ao ser iniciada, a interface lê a configuração via Rust. Adicionado um comando de criação de categoria digitado para a próxima etapa.
- A entrada JSON usa um arquivo temporário, substituição atômica e backup. A recuperação preserva o original danificado.

### Etapa 2. Integração do sistema

- Uma janela sem moldura é aberta na área de trabalho do monitor ativo. Visibilidade de alternância de bandeja e chave global. A reinicialização ativará a instância existente.
- Se o Windows rejeitar a combinação padrão, você poderá escolher uma combinação diferente para a sessão atual. Um novo registro precede a liberação do anterior.
- A caixa de diálogo de seleção nativa abre o diretório no Explorer. Enquanto o usuário seleciona uma pasta, o inicializador permanece visível. O comando “Sair” na bandeja encerra o processo.

### Estágio 1. Inicialização

- Adicionada janela base Tauri 2, página inicial russa em HTML/CSS e Vanilla JavaScript, logotipo local e ícone Lucide.
- Build Vite configurada, versão de leitura do Tauri e políticas de segurança separadas para desenvolvimento e frontend integrado.
- Uma arquitetura, um roteiro de oito fases, instruções de desenvolvimento e um registro de revisão foram preparados.
- Em 6 de dezembro de 2026, no Windows 11 x64, foram testados lançamento via Tauri dev, lançamento independente do release EXE com Vite desligado, recebimento da versão via IPC e fechamento regular da janela.
