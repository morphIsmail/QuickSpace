# QuickSpace

[English](README.en.md) · [普通话](README.cmn.md) · [हिन्दी](README.hi.md) · [Español](README.es.md) · [العربية الفصحى](README.ar.md) · [Français](README.fr.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Bahasa Indonesia](README.id.md) · [اردو](README.ur.md) · [Русский](README.ru.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [Naijá](README.pcm.md) · [مصرى](README.arz.md)

O QuickSpace reúne em uma só janela as pastas, os aplicativos e os sites que você mais usa no Windows 11 x64.

- Pressione `Ctrl+Alt+Space` para abrir o iniciador e pesquise por nome, caminho ou categoria.
- Agrupe os atalhos por tarefa e use cores e ícones para reconhecer cada cartão de relance.

![Janela vazia do QuickSpace com o botão para adicionar a primeira pasta](../screenshots/demo-1.jpg)

![QuickSpace com categorias e quatro cartões de atalhos](../screenshots/demo-2.jpg)

Última atualização do README em 9 de dezembro de 2026.

## Instalação no Windows 11 x64

1. Execute [QuickSpace_1.2.0_x64-setup.exe](../../src-tauri/target/release/bundle/nsis/QuickSpace_1.2.0_x64-setup.exe). O assistente instala o aplicativo para o usuário atual. O pacote inclui o instalador offline do Microsoft Edge WebView2 Runtime. O QuickSpace não tem assinatura digital. Escolha um dos 15 idiomas na primeira tela do instalador. O inglês é o idioma padrão. Depois, você pode mudar o idioma nas configurações.
2. Abra o QuickSpace pelo menu Iniciar e escolha se ele deve iniciar com o Windows. Clique em «Adicionar pasta», selecione o diretório e salve o cartão. Para mostrar a janela depois, pressione `Ctrl+Alt+Space`.
3. Para desinstalar, escolha «Sair» na área de notificação e abra Configurações → Aplicativos → Aplicativos instalados → QuickSpace → Desinstalar. A remoção dos dados do usuário é opcional. Para transferir a coleção, exporte o JSON antes.

## Dados locais

Na primeira execução, o QuickSpace cria uma configuração vazia em `%LOCALAPPDATA%\app.quickspace.launcher\config.json`. Ao lado, `config.backup.json` guarda o último estado válido anterior à alteração. Se o arquivo principal estiver danificado, o aplicativo salva os bytes originais em `config.corrupt-<UUID>.json` e restaura a cópia válida. A janela mostra um erro se não houver cópia válida ou se a versão do esquema for incompatível.

## Como usar o iniciador

No formulário de pasta ou atalho, escolha um ícone na grade e uma das 24 cores. O editor de categorias usa as mesmas cores. Ao renomear, deixe as amostras sem seleção para manter uma cor personalizada anterior.

«Adicionar atalho», ao lado de «Adicionar pasta», aceita o caminho de um programa ou o endereço de um site. Clique em «Escolher EXE…» ou digite um link com `https://` ou `http://`. Dê um nome ao cartão e salve. Um clique inicia o programa ou abre o site no navegador padrão.

- As abas «Favoritos» e «Recentes» começam ocultas. Em Configurações → Dados, ative «Mostrar a aba Favoritos» para ver os cartões marcados pelo menu de contexto. «Salvar histórico de aberturas» ativa separadamente a aba «Recentes» com os dez últimos atalhos abertos. Ocultar as abas preserva as marcações e o histórico. Um botão separado limpa o histórico.
- Clique na engrenagem ou pressione `Ctrl+,` para escolher a visualização dos cartões. A lista mostra o caminho completo. No modo compacto, o nome fica ao lado do ícone. A escolha permanece após reiniciar. Pastas inacessíveis recebem a indicação «Indisponível».
- `Ctrl+F` leva à busca, `Ctrl+N` abre o formulário de adição e `Ctrl+1` a `Ctrl+9` selecionam as abas da esquerda para a direita. Na busca, pressione ↓ para selecionar um resultado. As setas percorrem os cartões, Enter abre o selecionado e Tab avança para o próximo controle.
- «Gerenciar categorias», no topo, permite definir ou editar o nome e a cor. Arraste a alça à esquerda para mudar a ordem. Os cartões de uma categoria excluída permanecem na aba «Todos».
- Clique em «Adicionar pasta». Cole o caminho, clique em «Escolher pasta…» ou arraste o diretório do Explorador de Arquivos. Confira nome, categoria, ícone e cor antes de salvar. Caminhos duplicados ou inacessíveis exigem confirmação adicional.
- Clique no cartão para abrir a pasta. O menu do botão direito permite copiar o caminho, editar o cartão, mudar a categoria ou excluir o atalho. O conteúdo da pasta no disco é preservado.
- Arraste o cartão para salvar sua nova posição. Na aba de uma categoria, apenas os cartões dela mudam de ordem. Limpe a busca antes de reordenar.
- Pressione `Ctrl+Alt+Space` ou clique no ícone do QuickSpace na área de notificação para mostrar ou ocultar a janela. O Windows pode colocar o ícone no menu de ícones ocultos.
- Se o Windows não conseguir registrar a combinação de teclas, clique em «Alterar combinação» no rodapé. Defina, por exemplo, `Ctrl+Alt+F8` ou restaure `Ctrl+Alt+Space`. A combinação válida é mantida entre execuções.
- O botão de seta, Esc e o comando de fechar do sistema ocultam a janela. Executar o EXE novamente mostra a instância existente. Para encerrar, escolha «Sair» no menu de contexto do ícone.

## Configurações e transferência de dados

Na primeira execução, você pode ativar a inicialização com o Windows. Depois, altere essa opção em «Geral» ou no menu da área de notificação. Com a inicialização oculta, a partir da segunda execução aparece apenas o ícone. Abra a janela com o atalho de teclado, pelo ícone ou executando o EXE novamente.

Em «Aparência», ajuste tema, visualização dos cartões, largura, altura máxima, posição e opacidade do fundo. Em «Geral», configure também a ocultação da janela, a restauração da aba e a confirmação ao excluir atalhos.

Em «Dados», exporte JSON, abra a pasta de configuração, importe um arquivo ou restaure os padrões. Antes da confirmação da importação, o QuickSpace valida o arquivo, cria um backup e mostra a quantidade de categorias e atalhos e como ficará a inicialização automática. Restaurar os padrões preserva a coleção e o histórico.

Em Configurações → Dados, escolha «Limpar coleção…» e confirme. O QuickSpace salva um JSON completo na subpasta `exports` da pasta de configuração antes de remover cartões e categorias. Se a exportação falhar, a coleção é preservada. Use «Importar JSON…» para restaurá-la.

## Preparar o ambiente de desenvolvimento

1. Instale o Node.js 24 LTS com npm ou outra versão compatível com `engines.node` em `package.json`. Confira `node --version` no terminal que usará para compilar.
2. Instale o Microsoft C++ Build Tools com «Desenvolvimento para desktop com C++», MSVC x64/x86 e Windows SDK. Verifique a instalação do Microsoft Edge WebView2 Runtime.
3. Instale o Rust estável 1.94 ou posterior via rustup e selecione `stable-x86_64-pc-windows-msvc`. Os comandos `rustc -Vv` e `cargo -V` devem funcionar no PowerShell. [Pré-requisitos do Tauri para Windows](https://v2.tauri.app/start/prerequisites/).
4. Na raiz do projeto, instale as dependências e verifique o ambiente.

```powershell
npm.cmd ci
npm.cmd run tauri -- info
```

O primeiro download das ferramentas e dos pacotes requer internet. A interface e os ícones vêm no aplicativo.

## Execução em desenvolvimento

```powershell
npm.cmd run tauri -- dev
```

O Tauri inicia o Vite em `127.0.0.1:1420` e abre uma janela nativa. Se a porta estiver ocupada, libere-a antes. Para trabalhar apenas com HTML e CSS, execute `npm.cmd run dev` e abra o endereço local indicado. Dentro do aplicativo, é possível consultar a versão via IPC.

## Compilação

```powershell
npm.cmd run build
npm.cmd run tauri -- build --no-bundle
```

O primeiro comando verifica a compilação do frontend em `dist/`. O segundo incorpora os recursos e gera `src-tauri/target/release/quickspace.exe` com MSVC x64. Para executar o EXE, bastam Windows 11 x64 e WebView2.

Execute `npm.cmd run tauri -- build --bundles nsis` para gerar o instalador. Na primeira vez, o Tauri baixa o NSIS e o pacote offline do WebView2. O instalador fica em `src-tauri/target/release/bundle/nsis/`. [Distribuição com Tauri no Windows](https://v2.tauri.app/distribute/windows-installer/).

<a id="support"></a>

## Apoie o autor

Se o QuickSpace economiza seu tempo, você pode apoiar o desenvolvimento com uma doação voluntária. Obrigado pelo apoio!

Ao transferir USDT, selecione na carteira a mesma rede indicada na linha do endereço.

| Moeda | Rede | Endereço de recebimento |
|---|---|---|
| USDT | TON | `UQAPT3mmPg193faFVScymcMPNTx5CLhYv63y1b8TnhgLQe54` |
| USDT | Tron (TRC-20) | `TRTkLwjxXET66bApx7ncnsBqMDtgvsR3Eh` |
| USDT | Ethereum (ERC-20) | `0xbC3C33CeA120F0Cb181fB4700C88a79e8aAA8BD9` |
| USDT | Solana | `AnySNuzgcweAEnkvpZTwrbJVh1h1xArejkpPotefeS9F` |
| BTC | Bitcoin | `bc1qq4lfzz2ndj642l4q5rmcxx6cs6f8vkpfv3upcy` |

## Documentação

O QuickSpace é distribuído sob a licença MIT. Ela permite usar, modificar e distribuir o programa, inclusive para fins comerciais. Preserve o aviso de direitos autorais e a licença nas cópias ou partes substanciais do programa. Componentes de terceiros seguem os termos dos respectivos titulares. [Licença completa do QuickSpace](../../LICENSE.txt).

- [Especificação do projeto](../../translations/SPEC.pt.md) e [cópia na documentação](../translations/SPEC.pt.md).
- [Arquitetura e divisão de responsabilidades](../translations/ARCHITECTURE.pt.md).
- [Etapas, tarefas e critérios de aceitação](../translations/ROADMAP.pt.md).
- [Cenários de teste, ambiente e resultados obtidos](../translations/TESTING.pt.md).
- [Histórico de alterações](../../translations/CHANGELOG.pt.md) e [instruções de desenvolvimento](../../translations/AGENTS.pt.md).
