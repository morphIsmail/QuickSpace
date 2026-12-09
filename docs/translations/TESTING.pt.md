# Verificando o QuickSpace

[English](TESTING.en.md) · [普通话](TESTING.cmn.md) · [हिन्दी](TESTING.hi.md) · [Español](TESTING.es.md) · [العربية الفصحى](TESTING.ar.md) · [Français](TESTING.fr.md) · [বাংলা](TESTING.bn.md) · [Português](TESTING.pt.md) · [Bahasa Indonesia](TESTING.id.md) · [اردو](TESTING.ur.md) · [Русский](TESTING.ru.md) · [Deutsch](TESTING.de.md) · [日本語](TESTING.ja.md) · [Naijá](TESTING.pcm.md) · [مصرى](TESTING.arz.md)

[QuickSpace README](../readme/README.pt.md)

### Versão 1.1.2 - ícones e cores

No WebView2 nativo, foram verificadas a visibilidade de todos os 20 ícones SVG ao abrir um formulário, a ausência de seleção de cores do sistema, a coincidência de 24 amostras em ambos os formulários e a atualização da visualização. Cartões de pasta e site e cartões de categoria foram criados. Após a reinicialização, foi verificada a leitura dos ícones e cores selecionados. Quando você renomeia um cartão e uma categoria com as mesmas cores personalizadas, ambas as cores são preservadas. Passou em todos os 19 testes Rust.
### Versão 1.1.0 - programas e sites

Em WebView2 em Windows, o botão “Adicionar atalho” abriu um formulário e “Selecionar EXE...” abriu a caixa de diálogo de seleção de arquivos do sistema. A partir dele foi selecionado um programa de teste com um espaço e cirílico no nome. Clicar no cartão salvo iniciou o programa, que foi confirmado pelo arquivo de controle criado. No segundo cartão, o endereço HTTP foi inserido manualmente. Após o clique, o servidor de teste recebeu uma solicitação do navegador com o caso e os parâmetros do caminho esperado. Concluiu 19 testes Rust, incluindo teste de formatos de destino e leitura de flashcards antigos.
## Etapa 1 - procedimento de verificação no Windows

1. Em um diretório de trabalho limpo com fontes, execute `npm.cmd ci`. Verifique `node -v`, `cargo -V`, `rustc -Vv` e `npm.cmd run tauri -- info`. A arquitetura de destino é x86_64 MSVC.
2. Execute `npm.cmd run build`. Verifique `dist/index.html` e JS/CSS local. O lançamento `npm.cmd run dev` deve ter o mesmo endereço que `build.devUrl`.
3. Execute `npm.cmd run tauri -- dev`. Aguarde a janela do QuickSpace, leia a mensagem “Suas pastas favoritas estão sempre à mão” e versão 1.0.0. O mapeamento de versão verifica a chamada do JS por meio do IPC permitido. Feche a janela e espere o Vite parar. (RU: «Ваши любимые папки всегда под рукой»)
4. Execute `npm.cmd run tauri -- build --no-bundle`. Execute `src-tauri/target/release/quickspace.exe` quando o servidor de desenvolvimento estiver parado. Verifique o mesmo texto, ícone, versão e encerramento normal do processo.
5. Verifique se [`SPEC.md`](../../translations/SPEC.pt.md) e [`docs/SPEC.md`](SPEC.pt.md) correspondem usando SHA-256. Registre versões, observações e erros no log abaixo.

## Matriz para próximos passos

| Estágios | Cheques |
|---|---|
| 2, 7 | Primeira e repetida inicialização, uma instância, mostrando e ocultando da bandeja e usando a chave global, lidando com um conflito, abrindo o Explorer, perdendo o foco, trabalhando com diálogos modais, saída explícita. |
| 3 | Autotestes Rust para modelos, validação, migrações, versão desconhecida, primeira e segunda leitura, gravações concorrentes, falha de gravação, recuperação de uma cópia e salvamento de um original danificado. Verifique em diretórios temporários. |
| 4, 5 | CRUD de categorias e cartões, desvinculação de categorias, ordem na reinicialização, arrastar e soltar interno do explorer, pesquisa de campo e restauração de guias. Autotestes de operações básicas com cartões. Seleção de pasta do sistema, caminho manual, duplicado, cancelamento, erro de acesso. A remoção de um atalho preserva o conteúdo do diretório de teste. |
| 5, 6 | Pastas locais com espaços e cirílico, unidade externa, pasta UNC inacessível, capacidade de resposta quando o dispositivo é desconectado. Favoritos, três tipos de cartões, histórico de até 10 entradas, apagando e desabilitando histórico. Setas, Enter, Esc, Tab e combinações §13 dentro e fora dos campos de entrada. |
| 7 | Temas, opacidade e legibilidade, salvando configurações após reinicialização, execução automática com consentimento, redefinição. Importe e exporte através de caixas de diálogo do sistema, backup, cancelamento e arquivo inválido. |
| 8 | Windows 11 x64 sem Node/Rust, instalando e desinstalando NSIS, rodando offline, vários monitores, escala 100%, 125%, 150% e 200%. Com 500 cartões, meça a aparência de uma janela já em execução (alvo ≤200 ms), pesquisa (alvo ≤50 ms), alternância de guias, carga em segundo plano e memória. |

## Registro de testes

### Versão 1.1.3 - movendo guias de categoria

Na janela nativa Windows, coleções com 1, 6 e 60 categorias foram testadas em larguras de 360 ​​e 720 pixels lógicos. Em um teste com 60 categorias, as abas ocuparam 31 e 14 linhas, respectivamente. Não houve overflow horizontal, inclusive o título longo sem espaços. Em todos os seis casos, clicar na última aba filtrava os cartões, deixando a linha inferior da janela visível. Passou em todos os 19 testes Rust.

### Versão 1.1.1 - menus de contexto

Na janela nativa Windows, clicar com o botão direito no fundo do cabeçalho não abriu o menu. Clicar com o botão direito no cartão abriu seu menu, a partir do qual o formulário de edição foi acessado com sucesso. No campo de busca, os comandos “Copiar” e “Colar” são verificados através do menu padrão WebView2 com a área de transferência e o valor final do campo lido. “Salvar como” e “Imprimir” estavam faltando no menu. A entrada de voz foi exibida no subitem “Outras ferramentas”. Todos os 19 testes Rust foram aprovados.

### Versão 1.0.2 - visibilidade das guias do sistema

Em um perfil separado Windows, na primeira inicialização, ambas as caixas de seleção ficam desmarcadas. Na seção “Dados”, todas as quatro combinações de configurações são verificadas. Quando você oculta a guia Favoritos ativa, a guia Todos é selecionada. Após a reinicialização, a escolha do usuário foi restaurada. A configuração antiga sem o campo `showFavorites` carregado com Favoritos ocultos e o valor `showRecent` salvo. Passou em todos os 18 testes Rust.

### Versão 1.0.1 - painel superior

Em uma janela nativa Windows com perfil separado, a ordem dos botões da barra superior foi verificada: adicionar pasta, categoria, configurações, ocultar. Uma tentativa de chamar o comando removido `choose_and_open_folder` via IPC foi rejeitada. Uma ficha de catálogo temporária foi criada usando o formulário. Clicar no cartão abriu aquele diretório exato no Explorer e atualizou o histórico. Todos os 18 testes Rust foram aprovados.

### 7 a 8 de dezembro de 2026 – Etapa 8

A versão foi construída usando o comando `npm.cmd run tauri -- build --bundles nsis` em x64 MSVC. Passou na construção do Vite, `cargo fmt` e 18 testes de Rust com `--locked --offline`. Um novo teste de regressão verifica a leitura da ramificação de execução automática ausente em um perfil limpo do Windows.

| Verifique | Resultado medido |
|---|---|
| Tecla de atalho para 500 cartões | 15 exibições de uma janela já em execução. Do pressionamento até `IsWindowVisible` mediana 13,1 ms, máximo 28,4 ms com meta de 200 ms. |
| Pesquisar no WebView2 | 500 cartões, 10 categorias, 30 consultas com 0, 1, 50 ou 500 resultados. Do evento de entrada ao cálculo do layout, no máximo 18,2 ms. Até o próximo quadro, mediana 10,0 ms, percentil 95 24,3 ms, máximo 24,8 ms com meta de 50 ms. Este é o tempo até o quadro de retorno de chamada, sem medir a saída de pixels do monitor. Antes de armazenar nós em cache e strings de pesquisa, uma única amostra atingiu 154,5 ms. |
| Troca de abas e consumo em repouso | 12 switches com recálculo de layout, mediana 11,1 ms e máximo 14,1 ms. Após a ocultação, os sete processos QuickSpace e WebView2 combinados usaram 285,5 MiB de memória privada e 0,047 s de tempo de CPU em 5 s. Nesta execução, o WebView2 estava executando a porta de teste de diagnóstico. |
| Exibições | Em três monitores físicos, em 100%, uma janela de 720x600 apareceu no centro da área de trabalho de exibição do aplicativo ativo. Com coeficientes WebView2 de 1, 1,25, 1,5 e 2, foram verificadas a acessibilidade do resultado final e a ausência de overflow horizontal. |
| Unidade conectável | No Windows isolado, um VHDX separado é criado com um volume NTFS e um arquivo de controle. O cartão abriu o diretório Q: no Explorer. Após desconectar o volume, o QuickSpace mostrou uma mensagem indisponível. Após reconectar, o mesmo cartão abriu o diretório novamente, o conteúdo do arquivo de controle foi preservado. Nenhuma mídia USB física foi usada na execução. |

As verificações de coleta e pesquisa foram realizadas em uma versão com um identificador de perfil separado. As correções subsequentes diziam respeito à inicialização e execução automática do WebView2. Para repetir a medição, prepare 500 atalhos em 10 categorias em um perfil de teste, alterne a solicitação por um prefixo comum, categoria, um nome e texto faltante com limpeza de linha. Meça separadamente a aparência do HWND e a resposta do WebView2.

As verificações §30 para as primeiras sete etapas são fornecidas abaixo. O estágio 2 cobre teclas de atalho e janela do sistema, estágio 3 - salvar e restaurar, estágios 4-5 - categorias, cartões e arrastar e soltar. O estágio 6 inclui caminho UNC inacessível, estágio 7 - configurações, importação, exportação e login no Windows.

**Instalação e remoção.** No Windows Sandbox com Windows 11 Enterprise x64 (compilação 26100), a rede está desabilitada, Node.js, Cargo, Rust e MSVC estão ausentes no PATH. O NSIS final instalou o aplicativo em `%LOCALAPPDATA%\QuickSpace`. Sem definir externamente o caminho do ambiente, o WebView2 158.0.4370.61 foi carregado. Recebeu uma coleção vazia e uma oferta de inicialização automática russa. Após clicar em “Ativar” o comando de inicialização foi registrado no HKCU. Reinicializar o Windows convidado e fazer login novamente lançou o EXE instalado com `--autostart` com a janela oculta. Uma reinicialização mostrou uma instância funcionando. Após sair pela bandeja e excluir silenciosamente, o EXE, o desinstalador, a entrada dos programas instalados, o comando de execução automática e o atalho do menu Iniciar desapareceram. O SHA-256 do arquivo de configuração permaneceu o mesmo, o arquivo de controle no volume montado foi preservado.

**Correções baseadas nos resultados da execução.** Na imagem original do Sandbox, o registro do WebView2 indicou uma versão 157 ausente quando havia arquivos da versão 158. Inicialmente, a janela não abriu. Uma pesquisa de backup do ambiente do sistema permitiu que o aplicativo fosse executado na imagem recriada. Na primeira tentativa de habilitar a execução automática, a ausência do valor Run foi interpretada incorretamente como falha. O processamento do código HRESULT foi corrigido e o script foi repetido em um perfil limpo. A instalação do Runtime do zero em uma máquina onde o WebView2 está completamente ausente não é confirmada separadamente. A tentativa de remover o registro legado na primeira imagem resultou no erro de atualização do Microsoft Edge `0x80040902`; era uma imagem com arquivos Runtime pré-existentes.

**Artefato.** `QuickSpace_1.0.0_x64-setup.exe`, 300.951.473 bytes. SHA-256 `1EEEF32CBDEB6D714316A6F8B605115F3AFE2694BBF563FC426FD5D24A5638C6`. O resultado da verificação do Authenticode é `NotSigned`.

**Escalonamento nativo, 8 de dezembro de 2026.** No monitor físico DISPLAY1, quatro escalas do sistema são definidas sequencialmente. Em cada modo, em cima de outra janela ativa, a tecla de atalho acessa o QuickSpace com uma coleção isolada de 500 cartões. As dimensões são obtidas por meio de `GetWindowRect` no contexto de Per-Monitor DPI Aware V2, DPI - por meio de `GetDpiForWindow`.

| Escala do Windows | DPI da janela | Tamanho da janela em pixels físicos | Tamanho da área WebView2 em pixels CSS |
|---|---:|---:|---:|
| 100% | 96 | 720 × 600 | 720 × 600 |
| 125% | 120 | 900 × 750 | 720 × 600 |
| 150% | 144 | 1080 × 900 | 720 × 600 |
| 200% | 192 | 1440 × 1200 | 720 × 600 |

Em todos os modos, a janela é aberta no centro da área de trabalho do display selecionado. Todo o resultado final é visível e não há estouro horizontal. Entrar no “Projeto 123” deixou um cartão, limpar retornou todos os 500. Os botões de configurações e fechar a caixa de diálogo processaram os cliques. Após a execução, DISPLAY1 retorna para 100%. A releitura das configurações confirmou a escala original de todos os três monitores. A etapa 8 está concluída. (RU: «Проект 123»)

### 7 de dezembro de 2026 – etapa 7

Windows 11 x64 passou em 17 testes Rust (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), build Vite e release build Tauri. Dois novos testes verificam a posição no cursor e na parte superior da área de trabalho com zoom de 150%, bem como o conteúdo do backup antes da confirmação da importação.

| Verifique | Resultado |
|---|---|
| Alterando tema, opacidade, largura, altura e posição no WebView2 | O tema da aparência foi alterado com sucesso. Com largura de 640 e altura máxima de 480 pixels lógicos, o WebView atingiu a largura especificada e atendeu à restrição de altura. O JSON carregado continha os valores selecionados. |
| Registro de combinação e conflito | Defina como `Ctrl+Alt+F8`. O teste foi realizado com `Ctrl+Alt+F9` antecedência via Windows. Uma tentativa de substituição apresentou erro, mas as combinações salvas e registradas permaneceram `Ctrl+Alt+F8`. |
| Erros de exportação, cancelamento e importação | Foram verificadas as caixas de diálogo do sistema para salvar e selecionar um arquivo, desmarcar e cancelar a substituição, falha com versão desconhecida do esquema de dados e conflito de chaves da configuração importada. O hash do arquivo de trabalho foi preservado em caso de falhas. |
| Redefinir e recuperar | O reset retornou a largura para 720 e a chave padrão, preservando o UUID do cartão. A importação reversa do JSON exportado restaurou o arquivo original, byte por byte. A cópia de backup correspondia ao estado imediatamente antes da importação. Após reiniciar, a categoria selecionada foi restaurada. |
| Explorador e bandeja | O diretório de dados de construção de teste é aberto. Os itens da bandeja abriram o formulário de adição e configuração. O comando “Sair” concluiu o processo normalmente. |
| Primeiro inicie e faça login no Windows | Em um Windows Sandbox separado, o EXE de versão regular é verificado. A princípio a execução automática foi desativada. Clicar em Habilitar criou uma entrada de inicialização com o caminho para o EXE e o argumento `--autostart`. Após reiniciar o sistema operacional convidado e fazer login novamente, o processo apareceu na sessão do usuário com uma janela oculta. A reinicialização mostrou esta janela. Desativar a execução automática por meio do menu da bandeja nativa removeu a entrada do Windows. |

A imagem do convidado continha arquivos WebView2, mas o aplicativo inicialmente relatou que o Runtime estava faltando. Para verificar, no perfil do convidado você indicou explicitamente o diretório do mecanismo instalado via `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER`. Após a verificação, o Sandbox único é concluído. Os testes da área de trabalho principal foram realizados com um ID de aplicativo e uma coleção de testes separados.

### 7 de dezembro de 2026 – etapa 6

Em Windows 11 x64 passou em 15 testes Rust (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), build Vite e build EXE. O novo teste de histórico testou o limite de dez registros, abrindo um caminho salvo uma vez, desativando a gravação e limpando e salvando cartões favoritos. A versão EXE carregou independentemente a interface integrada e saiu normalmente pela bandeja.

Os scripts funcionais são executados no WebView2 com um perfil separado. A coleção original tinha 14 cartões, incluindo um diretório com cirílico e um espaço, um caminho sem uma letra de unidade e um recurso UNC inexistente em `127.0.0.1`.

| Cenário | Resultado observado |
|---|---|
| Adicione um cartão aos favoritos através do menu, vá até a aba sistema, reinicie e desmarque. | A guia mostrou o mesmo cartão. O UUID da categoria e o tamanho da coleção são preservados. Desmarcar retornou o estado favorito vazio. |
| Abra um caminho inacessível e selecione um diretório existente usando a tecla Enter. Verifique a aba com o histórico concluído anteriormente. | O erro de abertura foi exibido na janela e o horário de abertura do caminho faltante foi deixado em branco. Explorer abriu o diretório selecionado. Após uma abertura bem-sucedida, seu cartão tornou-se o primeiro de uma lista de dez cartões. |
| Desative o histórico, limpe-o, abra o cartão novamente e reinicie o EXE. Em seguida, habilite a gravação do histórico. | Quando desativado, a guia desapareceu. As datas de abertura foram deixadas em branco após a limpeza e reabertura. Depois de ligá-lo, uma aba vazia apareceu. |
| Mude o bloco para o modo compacto e liste. Reinicie o aplicativo. | No modo compacto, o tamanho do ícone era de 18 pixels lógicos. A linha da lista mostrava o caminho salvo. Após uma reinicialização, a lista foi restaurada. |
| Mostrar cartões com letra de unidade ausente e diretório de rede inacessível. | Ambos foram marcados como “Indisponíveis”. A remoção física de uma unidade USB neste teste foi simulada pela falta de uma letra de unidade. |
| Envie atalhos e teclas de navegação via protocolo WebView2. | Verificado o foco da pesquisa, abrindo o formulário e configurações, navegando pelas abas e cartões, Enter, Tab e Esc. No formulário aberto, a combinação de troca de abas não alterou o contexto. |

A primeira execução revelou a dependência do Enter da ativação do botão padrão no WebView2. Depois de processar explicitamente a chave, uma segunda execução verificou o erro de abertura e o lançamento bem-sucedido do Explorer.

### 7 de dezembro de 2026 – etapa 5

A equipe executou 14 testes Rust no Windows 11 x64, incluindo dois novos testes CRUD para operações de atalho e classificação. O comando `npm.cmd run tauri -- build --no-bundle` construiu o frontend do Vite e um EXE independente. Para testes funcionais, um segundo EXE foi usado com um identificador de aplicativo separado e diretórios com espaços e caracteres cirílicos. A versão normal também carregou a interface no WebView2 e foi concluída por meio da bandeja.

| Cenário | Resultado |
|---|---|
| Insira um caminho existente, selecione um ícone e uma cor, altere o nome. Adicione novamente o mesmo caminho. | O nome foi substituído no caminho, a visualização foi atualizada. O segundo cartão apareceu somente após a confirmação do aviso. |
| No formulário, clique em “Selecionar pasta...”, selecione uma subpasta na caixa de diálogo do sistema e salve. Em seguida, clique no cartão do diretório pai. | O caminho e o nome selecionados aparecem no formulário. Um clique no cartão salvo abriu o diretório correto no Explorer e ocultou o inicializador. |
| Mostre a janela novamente e arraste a pasta para ela com o mouse no Explorer aberto. | Um formulário é aberto com o caminho e o nome reais da pasta. Após salvar e reiniciar, o atalho ficou presente na coleção. |
| Arraste o cartão e repita o gesto enquanto a pesquisa estiver ativa. | Após a primeira transferência, o pedido salvo foi alterado. A ordem foi mantida durante a busca. O teste Rust testou separadamente a permutação dentro da categoria, preservando as posições das cartas restantes. |
| Usando o menu de contexto, copie o caminho, mova o atalho para uma categoria, altere o caminho para ausente, cancele e confirme a exclusão. Tente adicionar um arquivo normal. | A área de transferência continha o caminho exato. A mudança de categoria permaneceu. Caminho inacessível requer confirmação. Cancelar salvou o cartão, a confirmação excluiu o rótulo. O arquivo de controle permanece no disco com o conteúdo original. Para um arquivo normal, o formulário apresentava um erro. |

Durante a reconstrução, o arquivo de dependência descompactado estava faltando no cache temporário do Cargo. Os pacotes foram restaurados do `Cargo.lock` existente em um cache separado em `src-tauri/target/`, após o qual `cargo test --manifest-path src-tauri/Cargo.toml --offline --locked` passou. No teste de diálogo do sistema Windows, o mesmo AutomationId foi encontrado para um item de lista e um botão. A verificação seleciona o botão por tipo de controle e confirma o retorno do caminho para WebView2.

### 7 de dezembro de 2026 – etapa 4

Em Windows 11 x64 passou em 12 testes Rust (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), montagem Vite e montagem EXE a `tauri build --no-bundle`. A versão normal EXE carregou a interface e configuração em WebView2 e saiu normalmente pela bandeja.

Os testes funcionais foram realizados em um assembly com um ID de aplicativo separado. Para repetição, use um cofre separado com contorno v1, duas categorias e dois cartões, um em cada.

| Ação | Resultado observado |
|---|---|
| Na aba “Trabalho”, encontre “Arquivo” por nome, fragmento de caminho `Photos` e categoria “Resto”, alterando maiúsculas e minúsculas e adicionando espaços. Insira uma string sem correspondência e limpe a pesquisa. (RU: «Архив», «Работа», «Отдых») | Para cada um dos três campos foi encontrado um cartão de categoria diferente. Se não houver correspondências, “Nenhuma pasta encontrada” será exibido. Após a limpeza, o cartão “Relatórios” de “Trabalho” fica visível novamente. (RU: «Отчёты», «Папки не найдены») |
| Crie uma categoria, altere seu nome e cor, arraste a categoria existente pelo marcador e exclua a categoria “Trabalho” com confirmação. Reinicie o aplicativo. (RU: «Работа») | A cor e a ordem salvas são verificadas. Para “Relatórios” o valor `categoryId` passou a ser `null`. Após a reinicialização, ambos os cartões ficam visíveis em “Todos” e a categoria vazia mostra sua mensagem. |
| Abra um cartão sem caminho local. | Uma mensagem aparece na janela indicando que o diretório não está disponível. |
| Abra uma configuração com 80 cartões e 20 categorias. | Ao mostrar o foco na pesquisa, a altura da janela é de 600 pixels lógicos. A lista de cartões rola verticalmente, as guias rolam horizontalmente. |

### 7 de dezembro de 2026 – etapa 3

`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked` completou 11 testes. Todos passaram, incluindo sete novos testes de armazenamento. Corrupção de arquivos, gravação simultânea e operações de bloqueio foram executadas em diretórios temporários separados.

| Cenário | Resultado |
|---|---|
| Reiniciar | Após a criação da categoria, a nova instância de armazenamento leu o mesmo UUID e nome. O backup continha a configuração anterior. |
| Modelos e versões | Um cartão salvo com caminho UNC inacessível passou por um ciclo de leitura e serialização. Campos inválidos, links e UUIDs duplicados são rejeitados. O despachante lê v1 e rejeita versões desconhecidas, incluindo versões acima do intervalo u32. |
| Recuperação | Depois que o arquivo principal foi danificado, os bytes originais foram salvos separadamente e os dados de trabalho foram restaurados a partir de uma cópia. A recuperação na ausência do arquivo principal também foi testada. Se houver dois arquivos danificados e uma versão não suportada, a gravação será bloqueada. |
| Conflito e falha de gravação | Após 12 consultas simultâneas, todas as categorias foram preservadas com números de série diferentes. O bloqueio da substituição de arquivos usando ferramentas do Windows resultou em um erro estruturado. O JSON original foi preservado, a reprodução ocorreu após a remoção do bloqueio. |
| Release EXE | Vite e Tauri montaram o aplicativo. Com dois lançamentos consecutivos, o WebView2 recebeu um esquema v1 com zero pastas e categorias via IPC. A cópia de backup estava presente, o SHA-256 do arquivo principal correspondeu quando reiniciado. Ambos os processos saíram da bandeja com código 0. |

### 6 a 7 de dezembro de 2026 – estágio 2

As verificações foram realizadas no Windows 11 x64 com WebView2. A cópia de teste da montagem final foi finalizada da bandeja com o comando “Exit”, código de saída 0.

Em 7 de dezembro, passamos novamente no `cargo fmt --check`, em quatro testes de unidade e na versão de lançamento do Tauri. Para o EXE resultante, foram verificadas separadamente a janela inicial, recebimento da versão via IPC, ocultação com botão, exibição com chave global e saída da bandeja. O SHA-256 do arquivo digitalizado é `45E549F5281520947956DD04A1EC0BE2D1A958B52CEB0543369B3D4714038256`.

| Cenário | Observação |
|---|---|
| Chave global | Windows rejeitou o registro de Ctrl+Alt+Space mesmo quando QuickSpace foi interrompido. Ctrl+Alt+Shift+Space está selecionado na interface. Esse atalho mostrou e escondeu a janela. Uma tentativa repetida de selecionar uma combinação ocupada salvou a que estava funcionando. |
| Bandeja e foco | Testei dois cliques consecutivos no ícone real da área de notificação, os comandos “Abrir QuickSpace” e “Sair”. Quando mudei o foco para o menu de contexto, o inicializador desapareceu. Não há botão QuickSpace separado entre os botões da barra de tarefas. |
| Ciclo de vida | Verificado a ocultação com o botão Esc e a solicitação de fechamento do sistema. O segundo EXE saiu com o código 0 e mostrou a primeira janela do processo. |
| Explorador e diálogo | O diretório "Check QuickSpace - Folder" é selecionado na caixa de diálogo do sistema. A correspondência do caminho aberto foi verificada através do Windows Shell. Após a abertura, o lançador desapareceu. Cancelamento verificado e chave global durante a seleção. Ao inserir um caminho ausente, o Windows mostrou uma mensagem, o inicializador permaneceu visível. (RU: «Проверка QuickSpace — папка») |
| Geometria | Em três exibições físicas a 100%, a janela 720x360 apareceu no centro dos espaços de trabalho 1920x1032, 2560x1392 e 1080x2512, incluindo coordenadas negativas. As escalas 125%, 150% e 200% são verificadas por teste de cálculo. A verificação do WebView2 nessas escalas de sistema permanece na matriz do Estágio 8. |
| Autotestes Rust | Os quatro testes abrangem centralização, limites de tamanho, caminhos inválidos e distinção entre diretório, arquivo e caminho ausente. O comando de nova tentativa é `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline` quando o cache está cheio. |

### 6 de dezembro de 2026 – etapa 1

Ambiente de origem - Windows 11 Education x64, build 26300, WebView2 Runtime 158.0.4370.61, sistema Node.js 21.7.3 e npm 10.5.0. Vite 8.4.1 requer Node.js `^20.19.0 || >=22.12.0`. Node.js 24.22.3 está disponível para desenvolvimento no Codex de tempo de execução local. Quando verifiquei inicialmente, Rust, MSVC e as bibliotecas SDK do Windows estavam faltando nos caminhos padrão.

| Verifique | Resultado |
|---|---|
| Integridade das especificações técnicas | Ambos os arquivos possuem SHA-256 `2B0D7F014BA366ECFE475F8580B09BBC4CC27033C65B2759C6C07BAB3E082764`. |
| Dependências de front-end | `npm ci` no Node.js 24.22.3 é executado usando um arquivo de bloqueio. A primeira execução do sistema `npm.cmd` selecionou o Nó 21 de seu diretório e retornou `EBADENGINE`. Para testes puros, a CLI do npm é executada por meio de um Node 24 compatível. |
| Servidor de construção e desenvolvimento | Vite 8.4.1 reuniu HTML, CSS, JS e SVG. Solicitações para `/`, `/main.js`, `/styles/base.css` e `/assets/logo.svg` retornaram HTTP 200 em `127.0.0.1:1420`. |
| Renderização do navegador | Um perfil separado do Edge testou o cabeçalho russo, a aparência do SVG do Lucide e o modo de navegador sem IPC. |
| Ambiente nativo | Ferramentas de compilação do Visual Studio 2022 (17.14.37906.3), MSVC 14.44 e Windows SDK 10.0.26100.0 instaladas. Testado x64 `kernel32.lib` e `rc.exe`. Final `tauri info` confirmado MSVC, WebView2, rustup 1.29.3, Rust/Cargo 1.100.1, alvo x64 MSVC e versões acordadas Tauri. |
| Release EXE | `tauri build --no-bundle` saiu com o código 0. Recebeu AMD64 PE de tamanho 8.901.120 bytes. Quando o Vite está desligado, a janela do QuickSpace é aberta. WebView2 carregou `http://tauri.localhost`, mostrou título russo, logotipo local, ícone Lucide e “Versão 1.0.0” via IPC. Fechar a janela encerrou o processo com o código 0. |
| Modo de desenvolvimento | `tauri dev` lancei o Vite e depurei o EXE sozinho. Na janela nativa, a fonte `http://127.0.0.1:1420`, são verificados o mesmo texto, ícone e versão. Após um desligamento normal, a CLI saiu com o código 0. A porta Vite e as portas de inspeção temporárias do WebView2 ficaram livres. |
| Alvo de teste Rust | `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml` coletou um alvo de teste. Existem 0 testes de unidade na fase de inicialização. Os testes de modelos e operações aparecerão junto com a implementação nas etapas 3 e 5. |

API JS e CLI Tauri 2.13.0 e Lucide 1.88.0 instalados. SortableJS será necessário para a etapa 5. Tauri 2.13.0 e tauri-build 2.8.0 são corrigidos em Cargo.lock. Ambas as caixas indicam um mínimo de Rust 1,92. Rust e Cargo 1.100.1 são instalados com o perfil mínimo em um diretório temporário. `cargo metadata --offline --locked --no-deps` confirmou a versão, destino binário e manifesto do aplicativo.

Os critérios da fase 1 foram atendidos. O teste da instalação em Windows limpo e a matriz resultante de cenários do sistema estão planejados para o estágio 8.

### Repita o teste com ferramentas temporárias

Nesta máquina, no terminal Codex, você pode selecionar novamente o mesmo ambiente para o processo atual do PowerShell. Ao limpar o diretório temporário do sistema, use uma instalação normal do Rust de [README](../readme/README.pt.md).

```powershell
$node24 = (Get-Command node.exe -All | Where-Object Source -like '*CodexPrimaryRuntime*' | Select-Object -First 1).Source
$rustTools = Join-Path $env:TEMP 'quickspace-stage1-rust-01a24c98'
$env:CARGO_HOME = Join-Path $rustTools 'cargo'
$env:RUSTUP_HOME = Join-Path $rustTools 'rustup'
$env:Path = (Join-Path $env:CARGO_HOME 'bin') + ';' + (Split-Path $node24) + ';' + $env:Path
$npmCli = Join-Path (Split-Path (Get-Command npm.cmd).Source) 'node_modules/npm/bin/npm-cli.js'
& $node24 $npmCli ci
& $node24 $npmCli run tauri -- dev
```

## 1.2.0 · 2026-12-09

Verificado no Windows 11. O instalador seleciona inglês por padrão. Os 15 idiomas e a preservação da escolha após reiniciar foram testados.
