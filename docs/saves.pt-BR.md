# Campanhas, pontos de restauração e custo do save

Salvar e voltar atrás é um jeito legítimo de jogar: arriscar uma lei, uma guerra ou um acordo e ver
no que dá, ou procurar, num país difícil, o caminho estreito que cumpre uma agenda. O cliente
facilita isso com pontos de restauração dentro da campanha. O formato do save da simulação não
muda: cada ponto é o mesmo snapshot do `world.lss`, gravado como arquivo a mais.

## Pasta da campanha

```
saves/<campanha>/
  campaign.ron        nome, país, data do jogo, quando foi jogada, regra de partida escolhida
  world.lss           estado atual (o que "Carregar" abre)
  points/
    <id>.lss          snapshot do ponto, igual ao world.lss
    <id>.ron          o que a lista mostra: tipo, motivo, nome, data do jogo, quando foi gravado, tamanho
```

`crates/bf-client/src/points.rs` cuida dos pontos: `list`, `record`, `rename`, `delete`, `prune`,
`restore`. Voltar a um ponto copia o `.lss` dele sobre o `world.lss` e abre a campanha naquela data;
os outros pontos ficam.

## Tipos de ponto

| Tipo | Quem cria | Sai sozinho? |
|---|---|---|
| Automático | o salvamento automático, a cada virada do calendário (mensal, trimestral, semestral, anual) | sim, na rotação |
| Antes de decisão | `State::restore_point_before(Reason)`, antes de uma decisão arriscada ou irreversível | sim, na rotação |
| Salvar rápido | `campaign.quick_save` (F5); cada um substitui o anterior | só pelo próximo salvar rápido |
| Salvo à mão | `campaign.save_named` (Ctrl+Shift+S), com nome | nunca |

O salvamento automático grava o ponto e o `world.lss` de uma vez (o mundo é serializado uma vez,
`SimHandle::save_to`). O ponto "antes de decisão" grava só o ponto.

**Ponto de entrada único.** Todo sistema que toma decisão arriscada chama
`restore_point_before(reason)` **antes** de mandar o comando: o pedido de save entra na fila da
simulação antes do comando, e o ponto guarda o mundo de antes. Liga e desliga em Configurações
("Ponto antes de decisão arriscada"). Hoje chama: mudança de lei (`GameCommand::SetLaw`). Os motivos
já existem para libertar território, aceitar acordo, declarar guerra e assinar tratado
(`Reason::Liberate`, `Accept`, `War`, `Treaty`), e esses sistemas chamam quando chegarem ao cliente.

**Carregar rápido** (F9) volta ao salvar rápido. Antes de voltar, grava onde o jogador estava como
ponto "Antes de voltar a outro ponto", para desfazer a volta.

## Rotação e disco

- **Pontos automáticos mantidos:** 3, 5 (padrão), 10 ou 20. Os mais velhos saem primeiro.
- **Teto de pontos por campanha:** 10, 30 (padrão), 60 ou 100. Passando dele saem os automáticos
  mais velhos. Pontos salvos à mão e o salvar rápido nunca saem sozinhos, mesmo além do teto.
- **Aviso de pasta grande:** 250, 500, 1000 (padrão) ou 2000 MB. A tela de Campanhas mostra o
  tamanho de cada pasta (em vermelho quando passa) e o jogo avisa uma vez por sessão.
- Configurações mostram "Cada ponto: ~X MB · N automáticos: ~Y MB · teto de M: ~Z MB", calculado
  do save mais recente no disco.

## Tela de Campanhas

À esquerda, as campanhas. Cada uma tem um botão "…" com Renomear, Apagar campanha e Abrir pasta
(`screens::saves::MenuItem`, ids `saves.menu.rename`, `saves.menu.delete`,
`saves.menu.open_folder`; o id `saves.menu.play_other` fica reservado para "Jogar com outro país").
À direita, os pontos da campanha selecionada: data do jogo, quando foi gravado (na hora local do
jogador; o arquivo guarda segundos Unix, em UTC), tipo e motivo; Voltar a este ponto, Renomear e Apagar. Tudo tem dica de tecla.

## Custo do save

Medido com `cargo test -p bf-client --release --test save_cost -- --ignored --nocapture` (dois
threads, Brasil, nesta máquina, com outras rodadas em paralelo). "Gravar" é serializar e escrever
com troca atômica (`.tmp` e `rename`); "carregar" é ler e reconstruir a sessão; "mês" é o tempo
médio de simular um mês nos três meses antes da data; "interface" é o que roda no thread da
interface depois que o ponto está no disco (registrar, girar a rotação, somar a pasta).

| Ano | Tamanho | Gravar | Carregar | Um mês | Automático mensal / mês | Interface |
|---|---|---|---|---|---|---|
| 1925 | 1,2 MB | 5 ms | 4 ms | 153 ms | 3,3 % | 0,3 ms |
| 1975 | 1,7 MB | 7 ms | 6 ms | 130 ms | 5,5 % | 0,3 ms |
| 2025 | 1,8 MB | 8 ms | 7 ms | 143 ms | 5,5 % | 0,3 ms |

O automático mensal custa 5,5 % do tempo de um mês de 1975 em diante; o trimestral, ~1,8 %, e o
anual, ~0,5 %. O padrão é o **trimestral** (abaixo de 2 %); as Configurações mostram o custo de
cada opção (`points::MONTHLY_COST_PERCENT`, o mensal medido em 2025, dividido pelos meses do
intervalo). Uma campanha com o teto de 30 pontos ocupa ~55 MB.

**A interface não trava.** A gravação roda no thread da simulação (`Command::Save`): a interface
segue desenhando o último snapshot e só lê a resposta (`try_recv`) a cada quadro; o trabalho dela
depois disso fica abaixo de 1 ms. O que pausa é a simulação, pelo tempo de gravar. A única espera
na interface é ao voltar a um ponto (salvar rápido, F9, ou "Voltar a este ponto"): ela espera os
saves na fila e grava o ponto de onde o jogador estava, o que é a troca de tela de qualquer jeito.

## Formato do mundo e migração

O contêiner do save (`laplace_schelling::save`) já tem versão e checksum. O snapshot do mundo,
dentro dele, é postcard, que não se descreve: um campo novo no `GameWorld`, ou em qualquer parte
dele, não lê como padrão, e o save antigo deixa de abrir. Por isso o snapshot tem cabeçalho e
versão (`bf_sim::save_format`):

```
| "BFWD" | versão: u32 LE | postcard(GameWorld) |
```

O cabeçalho do contêiner guarda a versão do jogo que gravou (`GAME_VERSION`, versão do pacote e
commit, como `0.0.1+92093bd4e`), para a mensagem de erro.

| Versão | O que entrou | Struct congelada |
|---|---|---|
| 0 | antes das comunidades na população | `compat::V0` |
| 1 | comunidades | `compat::V1` |
| 2 | estado das fronteiras (`borders`) | `compat::V2` |
| 3 | livro de dívidas entre Estados (`Economy::ledger`) | lê como a 4 |
| 4 | dívida acordada em tratado (`DebtTerm::Agreement`) e dissolução de país (`Operation::Dissolve`) | `compat::V4` (vale para a 3) |
| 5 | pesquisa que custa (obra pública de pesquisa, prioridade de pesquisa nas leis) | `compat::V5` |
| 6 | capital estrangeiro (`GameWorld::foreign`, #109); a primeira gravada com cabeçalho | `compat::V6` (economia `EconomyBeforeTrade`) |
| 7 | influência (`GameWorld::influence`, #110) | `compat::V7` (economia `EconomyBeforeTrade`) |
| 8 | estado dos tratados (`GameWorld::treaties`: reconhecimento entre Estados, #145) | `compat::V8` (economia `EconomyBeforeTrade`) |
| 9 | forças armadas (`GameWorld::war`, #115), vazias com as forças desligadas | `compat::V9` (economia `EconomyBeforeTrade`) |
| 10 | comércio com parceiro: `Economy::trade` (`econ::trade::TradeState`: número de países, valor exportado por par no ano corrente e no último ano, preferências por comprador e grupo), último campo do `Economy`, #113. Vazio e fora do hash enquanto a chave `trade_by_pair` estiver desligada | `compat::V10` |
| 11 | ensino por coorte e nível (`GameWorld::education`); vazio na migração. Com a regra `schooling` desligada continua vazio; ligada, a demografia monta no mês seguinte | `compat::V11` |
| 12 e 13 | nunca gravadas | — |
| 14 | capital que cruza fronteira: obras pagas de fora e lucro reinvestido (`ForeignState::building`, `retained`, #117). Vazios enquanto a chave `foreign_flow` estiver desligada | `compat::V14` |
| 15 | encomendas das forças (`CountryWar::queue`, `Formation::raised`, #151) | `compat::V15` |
| 16 | registro de cada linha do livro de dívidas (`paid`, `written_off`, `status`; a linha encerrada vai para `Ledger::closed`) e os acordos assinados em jogo (`TreatyState::agreements`). Sem registro enquanto a chave `ledger_record` estiver desligada | `compat::V16` |
| 17 | independência por movimento (`GameWorld::independence`, #136); vazia com a chave `independence` desligada | `compat::V17` |
| 18 | alavancas do orçamento (`GameWorld::levers`); vazias na migração: todos na regra, mesmo hash | `compat::V18` |
| 19 | reservada, nunca gravada | — |
| 20 | crises e guerras (`WarState::conflicts`, #157); vazias em paz | `compat::V20` |
| 21 | fila de obras públicas: a ordem que o governo fixou e as obras pedidas (`LeversState::works_order`, `requests`); vazias na migração | `compat::V21` |
| 22 | quebras de cláusulas em vigor e as causas que dão (`TreatyState::breaches`, `causes`); vazias na migração, e com elas vazias o hash é o de antes | `compat::V22` |
| 23 | chamadas de terceiros à guerra (`Conflicts::calls`, #184); vazias na migração | `compat::V23` |
| 24 | reputação das quebras (`TreatyState::reputation`, `reputation_on`); vazia e desligada na migração | `compat::V24` |
| 25 | mesa de negociação (`TreatyState::table`: propostas abertas e fechadas, respostas e denúncias pendentes); vazia na migração | `GameWorld` |

`decode_world` lê a versão e aplica a cadeia até a atual: `v0_to_v1 → v1_to_v2 → v2_to_now`
(a economia da 2 converte direto para a da 5: `v2_to_v5`), `v4_to_v5` (a 3 lê direto como a 4) e
`v5_to_v6`, `v6_to_v7`, `v7_to_v8`, `v8_to_v9`, `v9_to_v10`, `v10_to_v11`, `v11_to_v14`, `v14_to_v15`, `v15_to_v16`, `v16_to_v17` `v17_to_v18`, `v18_to_v20` e `v20_to_v21`, `v21_to_v22`, `v22_to_v23`, `v23_to_v24`, `v24_to_v25` (o comércio por par começa vazio; com a chave
ligada, se preenche na primeira semana; o ensino também começa vazio). Da 5 à 15 o livro de
dívidas é lido no formato de antes do registro das linhas (`treaty::LedgerBeforeObligations`,
por `deserialize_with`), com toda linha aberta e nada pago, e o estado dos tratados da 8 à 15
só com o reconhecimento
(`save_format::migrate`). Os saves sem cabeçalho, de antes deste formato, continuam abrindo pelas
tentativas de antes (da versão mais nova para a mais velha, com a cauda de listas vazias
completada). Um save de versão mais nova que o jogo não abre: a tela de Campanhas diz qual
versão gravou e qual o jogo lê. Um save danificado também aparece com explicação.

### A regra, em três linhas

1. Todo PR que muda o que o `GameWorld` grava sobe `save_format::WORLD_VERSION`.
2. E acrescenta um degrau: a struct da versão anterior congelada em `compat` e a função `vN → vN+1`.
3. O teste `world_schema` falha enquanto isso não for feito.

### Comando novo vai no fim do `GameCommand`

O save guarda o histórico de comandos em postcard, que grava cada variante pelo seu índice. Uma
variante inserida no meio do `GameCommand` muda o índice de todas as que vêm depois. Assim, um save
anterior lê o comando errado ou não carrega. Foi o que fizeram as cinco variantes das frentes
(#394) e o `SetMethod` (#391), consertados depois.

- Variante nova vai sempre no **fim** do enum, na ordem em que entra no main.
- O teste `command_order` compara a ordem com `tests/schema/commands.txt`. Ele falha com "a new
  variant goes at the end of the enum" se uma variante sai do lugar.
- Uma variante nova no fim pede `BF_BLESS=1 cargo test -p bf-sim --test command_order`, que só
  acrescenta linhas no fim do arquivo.
- Mudar os campos de uma variante que já existe também muda o save. Nesse caso, a variante antiga
  fica, e a nova forma entra no fim com outro nome.

### Registros para a tela

`GameWorld::records` (`crates/bf-sim/src/records.rs`, desde a versão 110) guarda o que a tela precisa
contar e a simulação esquecia: guerras encerradas, avisos de denúncia, termos das dívidas antes de
cada revisão, chegadas pelas vagas, saída de capital e o que a barrou, lucro estrangeiro que ficou
no país, contágio e níveis da confiança, exércitos de janeiro, data das agendas e pagamentos entre
governos.

- **Nenhuma regra lê os registros**, e o hash do mundo os deixa de fora: uma partida corre igual com
  ou sem eles (`tests/records.rs`). Uma regra que precise de um deles tem de guardá-lo como estado,
  dentro do hash.
- **Um save anterior abre com os registros vazios.** O que aconteceu antes não é inventado; uma
  agenda que já valia na primeira leitura fica sem data.
- **Tamanho:** os níveis da confiança ficam mês a mês por 20 anos e, antes disso, só os de janeiro;
  o que é "do mês" guarda só o último mês. Guerras, avisos, revisões, exércitos e pagamentos por ano
  crescem com a partida.

### Como acrescentar um campo ao mundo

Qualquer mudança no que o `GameWorld` grava (campo novo, removido, reordenado ou de outro tipo,
no mundo ou em qualquer parte dele) é uma versão nova:

1. Suba `save_format::WORLD_VERSION`.
2. Congele o formato que sai em `save_format::compat` como `V<antiga>`. Se a mudança foi numa
   parte (economia, demografia), congele o formato antigo da parte ao lado dela, como
   `econ::state::EconomyBeforeLedger`, e use-o na struct congelada.
3. Escreva `v<antiga>_to_v<nova>` em `compat` e o degrau em `save_format::migrate`.
4. Acrescente o formato antigo ao teste `game::tests::every_version_loads_with_its_hash`: um
   mundo de 1925 gravado nele abre com o mesmo hash, com e sem cabeçalho.
5. Grave o esquema novo: `BF_BLESS=1 cargo test -p bf-sim --test world_schema` escreve
   `crates/bf-sim/tests/schema/world-v<nova>.txt`. O teste falha enquanto o `GameWorld` não
   bater com o esquema da versão atual: mudar o mundo sem subir a versão não passa. O esquema de
   uma versão que já existe nunca é reescrito.
6. Variante nova **no fim** de um enum não muda os bytes do que já existe: suba a versão e leia a
   anterior como a nova (`3 | 4 => …` em `migrate`), sem struct congelada. Variante no meio,
   reordenada ou removida muda os índices: aí é struct congelada e migração.
7. Um enum novo no mundo aparece no teste do esquema como variantes faltando: acrescente-o à
   lista `trace!` de `tests/world_schema.rs`.

Dois PRs que sobem a versão ao mesmo tempo colidem no número e no esquema: quem entra depois faz
rebase, sobe para o número seguinte e regrava o esquema.
