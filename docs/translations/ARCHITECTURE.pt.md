# Arquitetura QuickSpace

[English](ARCHITECTURE.en.md) · [普通话](ARCHITECTURE.cmn.md) · [हिन्दी](ARCHITECTURE.hi.md) · [Español](ARCHITECTURE.es.md) · [العربية الفصحى](ARCHITECTURE.ar.md) · [Français](ARCHITECTURE.fr.md) · [বাংলা](ARCHITECTURE.bn.md) · [Português](ARCHITECTURE.pt.md) · [Bahasa Indonesia](ARCHITECTURE.id.md) · [اردو](ARCHITECTURE.ur.md) · [Русский](ARCHITECTURE.ru.md) · [Deutsch](ARCHITECTURE.de.md) · [日本語](ARCHITECTURE.ja.md) · [Naijá](ARCHITECTURE.pcm.md) · [مصرى](ARCHITECTURE.arz.md)

[QuickSpace README](../readme/README.pt.md)

Target v1.0 é um iniciador de diretório local para Windows 11 x64. As restrições do produto e os formatos de dados são especificados em [especificação do projeto](SPEC.pt.md). As partes implementadas estão listadas em [roteiro](ROADMAP.pt.md).

## Limites de aplicação

| Camada | Responsabilidade e limites |
|---|---|
| WebView2 e Vite | Vite coleta HTML, CSS, JS e recursos locais de `src/` a `dist/`. WebView2 exibe o assembly incorporado. Somente no modo de desenvolvimento a janela acessa o Vite no loopback. |
| Interface em Vanilla JS | Layout, caixas de diálogo, filtro, aba selecionada, foco, cartões visíveis. A busca funciona com base em dados já carregados. JS obtém a versão através da API oficial do Tauri. |
| Rust e Tauri 2 | Um processo possui a configuração, janela nativa, bandeja e integração do Windows. O código de lançamento está localizado em `src-tauri/src/main.rs`. Pequenos módulos são alocados à medida que são implementados. |
| Limite IPC | Para cada operação existem tipos explícitos de argumentos e resultados. Rust verifica valores, relacionamentos e caminhos válidos. O erro contém código estável e uma mensagem clara em russo. Na primeira etapa, a janela `main` só precisa de permissão para ler a versão. |

## Fluxo de dados

Quando iniciada, a janela recebe um instantâneo de `{config, restored}` a `get_config`. O sinalizador de recuperação permite notificar o usuário. O módulo `src/js/library.js` exibe guias e filtra esse instantâneo na memória. `src/js/categories.js` chama `create_category` e `edit_category` e pede o instantâneo atual. SortableJS passa ao Rust uma lista ordenada de UUIDs. A loja verifica sua integridade na mesma transação, o que preserva a ordem. A exclusão de uma categoria e a remoção de links para ela também são realizadas em uma transação.

## Repositório de esquema v1

O conteúdo das guias do sistema é calculado a partir de `favorite` e `lastOpenedAt`. Mostrar “Favoritos” está definido como `settings.showFavorites`, mostrar “Recentes” e o histórico de gravação está definido como `settings.showRecent`. No novo perfil, ambos os valores são `false`. Ao ler o esquema v1 anterior, o campo ausente `showFavorites` recebe o valor `false`. Após abrir com sucesso no Explorer, `library.rs` verifica novamente se o caminho corresponde ao atalho e registra a hora se o histórico estiver habilitado.

`availability.js` a `IntersectionObserver` enfileira cartões que caem na área de rolagem. O comando `check_saved_folder` pega um UUID e retorna o caminho verificado junto com o resultado. A verificação de metadados é realizada após a liberação do bloqueio de armazenamento. Até três verificações são executadas simultaneamente. O resultado é reutilizado por 30 segundos e atualizado na próxima vez que o cartão for mostrado. Não há temporizador de pesquisa de disco.

`cards.rs` aceita campos de atalho editáveis ​​até `save_card`. As verificações de diretório são executadas no thread de trabalho antes que o bloqueio de armazenamento seja adquirido. A comparação e a gravação de caminhos ocorrem em uma transação. O frontend exibe um aviso e envia uma confirmação separada para a duplicata e para o caminho inacessível. O ID, o pedido e a hora de criação de um cartão existente são preservados quando editado.

`change_cards` aceita exclusões, alterações de categoria e trocas de UUID. Ao classificar dentro de uma categoria, Rust reorganiza apenas as posições que ocupa na ordem geral. A transferência de diretório externo para o WebView abre da mesma forma que a entrada manual e a seleção do sistema. A classificação dentro da grade é controlada por SortableJS no modo `forceFallback`. [Eventos de drag Tauri](https://v2.tauri.app/reference/javascript/api/namespacewebview/#ondragdropevent).

`models.rs` lê o cabeçalho `schemaVersion` antes de analisar os campos e, em seguida, verifica tipos, valores e referências. A versão 1 é o primeiro esquema de dados lançado. Quando a próxima versão estiver disponível, a conversão da v1 é adicionada ao gerenciador `decode` com um teste para garantir que os dados da versão anterior sejam preservados. Atualmente, uma versão numérica desconhecida para de carregar e restaurar este arquivo.

`config.rs` obtém o diretório da API Tauri Path. Cada solicitação lê dados em um thread de trabalho. Um mutex de uma única instância de aplicativo cobre o ciclo de leitura, modificação, verificação e gravação. Após a validação, Rust grava a configuração anterior em um backup e substitui o arquivo principal. Para cada substituição, um arquivo temporário é criado no mesmo diretório, `sync_all` é chamado e depois `persist`. O erro é retornado ao código de chamada antes da operação ser confirmada. Se ambos os arquivos estiverem danificados, eles serão salvos para recuperação manual.

## Integração de Sistemas Estágio 2

`main.rs` conecta primeiro a instância única. Executando novamente, os itens de menu em `tray.rs` e o manipulador de chaves em `shortcuts.rs` acessam o mesmo controlador em `window.rs`. Leva em consideração o espaço de trabalho, DPI e método de posicionamento salvo. Para o modo Near Cursor, o monitor é determinado pelo ponteiro. A combinação salva é lida na configuração e o resultado do seu registro no Windows fica disponível via `current_shortcut`.

Em `folders.rs`, o comando `pick_card_path` retorna o diretório ou caminho EXE selecionado na caixa de diálogo do sistema para o formato de cartão. Ao abrir um cartão salvo, `open_saved_folder` obtém seu caminho do armazenamento por UUID. O módulo `targets.rs` verifica o tipo de destino no thread de trabalho. O diretório é aberto com a ação do Windows `explore`, o link HTTP/HTTPS com a ação `open`, o programa local com `Command::new` com o caminho completo para o EXE e sem argumentos. A disponibilidade do site não é verificada por uma solicitação de rede. A caixa de diálogo do sistema e o editor de categorias fazem uma pausa para ocultar a janela quando o foco é perdido. Quando a janela é exibida, o evento `launcher-shown` retorna o foco para a busca. As alterações na altura do conteúdo são passadas de `ResizeObserver` para `window.rs`, onde o tamanho é limitado à área ativa do monitor.

## Soluções para os próximos passos

- **Configurações e alterações do sistema.** `settings.rs` serializa as alterações nas configurações junto com o registro combinado e a alternância de execução automática. Se o salvamento falhar, ele restaura os valores anteriores do sistema. `autostart.rs` define o modo `auto-launch` para `CurrentUser`. A entrada Executar pertence ao usuário atual, mesmo em um processo elevado. Na leitura, é levado em consideração o desligamento através do gerenciador de tarefas. O desinstalador NSIS remove a entrada da mesma partição HKCU.
- **Troca de configuração.** `data.rs` aceita a operação e o caminho é selecionado na caixa de diálogo do sistema. Antes de confirmar a importação, Rust valida o arquivo e salva o estado atual em uma cópia de backup. Antes da substituição, a condição sob a fechadura é verificada novamente. O último parâmetro tab aceita o UUID da categoria do usuário, tecla tab calculada ou `null`.
- **Window.** O processo residente separa mostrar, ocultar e sair explicitamente. A posição é calculada na área de trabalho do monitor ativo, levando em consideração o DPI. Quando exibido, o foco retorna à pesquisa. Enquanto a caixa de diálogo ou edição estiver aberta, a ocultação devido à perda de foco será bloqueada. Vemos o primeiro lançamento, a execução automática oculta é aplicada de acordo com as configurações.
- **Storage.** Rust obtém o diretório de dados por meio da API Tauri Path. `config.json` contém `schemaVersion`, configurações, categorias e cartões com UUID e ordem estáveis. Cartões sem categoria possuem `categoryId: null`. Todos, Favoritos e Recentes são visualizações calculadas. O histórico de abertura é derivado de `lastOpenedAt` após uma abertura bem-sucedida.
- **Integridade.** As alterações passam por um proprietário de registro. O estado validado é salvo em um arquivo temporário próximo ao principal, em seguida o arquivo de destino é substituído, levando em consideração a semântica de substituição no Windows. O último `config.backup.json` válido é armazenado. Os bytes danificados são armazenados separadamente antes de serem restaurados. Uma versão futura do esquema deve bloquear explicitamente as gravações. As importações são verificadas e uma cópia é preparada antes da confirmação da substituição.
- **Velocidade.** Verifique a disponibilidade mediante solicitação, limite o número de verificações simultâneas, descarte resultados desatualizados. Arrastar e soltar elementos através do SortableJS usa a ordem interna dos cartões. Pastas externas passam pelo evento Tauri. Ambos os caminhos de entrada são verificados juntos no Windows.
- **Recursos e distribuição.** Lucide está incluído na compilação local com ícones separados. A fonte do sistema é Segoe UI. O pacote de destino é NSIS EXE x64, o usuário final precisa do WebView2. A v1.0 não possui a parte do servidor, páginas externas, telemetria e atualizações automáticas.

A pesquisa usa sequências preparadas de título, caminho e categoria. O cartão retém seu nó DOM entre as solicitações. Quando a configuração muda, a interface atualiza o índice e redefine o cache do nó.

O instalador NSIS para o usuário atual inclui o pacote WebView2 independente. Na inicialização, `runtime.rs` primeiro verifica a detecção padrão do WebView2. Se o bootloader não encontrar um ambiente instalado e o caminho não for especificado explicitamente, o QuickSpace verifica o diretório do sistema Microsoft EdgeWebView em Arquivos de Programas (x86) e especifica a versão mais recente encontrada para seu processo. [Opções do carregador WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/webview2-idl).

Materiais de referência para desenvolvimento. [Configuração do Vite](https://v2.tauri.app/start/frontend/vite/) · [Capabilities](https://v2.tauri.app/security/capabilities/) · [Requisitos do Windows](https://v2.tauri.app/start/prerequisites/).

## 1.2.0 · 2026-12-09

O Rust e a interface compartilham um catálogo local de traduções. O idioma selecionado é salvo em `settings.language`.
