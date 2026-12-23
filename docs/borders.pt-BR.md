# Fronteiras: mudança de dono, nascimento e morte de países

Estado: desenho (parte A, integrada no #73) com as decisões do dono de 2026-11-17 (seção 6). Nada
aqui roda no tick ainda. A operação entra na parte B, o primeiro gatilho (independência por
movimento) na parte C.

Hoje o mapa político é o de 1925 para sempre: em 2025 a Índia ainda é o Raj, a África ainda é
colônia, a URSS não se dissolve. Este documento define **a operação de mudar o dono de um
território**, de que dependem a descolonização (fase 3), a paz com perda de território (fase 5) e
os fios históricos da fase 7 (`history-rails.pt-BR.md`).

Princípios, os de sempre (`architecture.pt-BR.md`): causa visível, pouco sorteio, determinismo.
**Nenhuma mudança de fronteira acontece por data.** As datas reais de
`data/history/borders.ron` são referência para o placar, como os anos das tecnologias.

## 1. Auditoria: o que é indexado por país, mercado ou território

O índice de país é o mesmo em toda parte: a ordem do cenário, que é o índice de
`GameWorld::countries`, de `econ.markets`, de `politics.*` e de `research.*`. `Region::market`
aponta para ele; `Region::colony` separa metrópole e colônias do mesmo mercado. A demografia nova
(PR #54) acrescenta o **território** (`demography::TerritoryId`: metrópole ou colônias de um mercado).

Daí a primeira regra: **o índice de país é estável.** País novo entra no fim de todas as tabelas;
país que morre fica no lugar, sem estados (lápide), e pode renascer com a mesma etiqueta (os
bálticos em 1991, a Áustria em 1945). Nada é removido, nada é renumerado, e um save antigo continua
apontando para o mesmo país.

Legenda das regras de repartição: **p** = parcela da população do antigo dono que sai com os
estados; **w** = parcela econômica, o valor adicionado a preço-base das plantas dos estados que
saem (`Method::value_added` × níveis × ocupação, mais a subsistência), sobre o do antigo dono
inteiro. As duas se calculam na hora da operação, do estado salvo, sem sorteio.

### Vai com o estado (nada a fazer)

| O quê | Onde | Observação |
|---|---|---|
| Pops (tamanho, emprego, renda, poupança, satisfação) | `Region::pops` | a poupança das famílias é dinheiro delas e vai junto |
| Plantas (níveis, método, desgaste, lucro) | `Region::plants` | o dono da planta é o mercado da região: hoje não existe planta de dono estrangeiro (ver "Capital estrangeiro") |
| Jazidas, terra, subsistência, produtividade, alfabetização | `Region` | |
| Bens locais (transporte, eletricidade antes da rede) | `Region::local` | preço e razões continuam; a oferta às vizinhas passa a valer só dentro do novo mercado |
| Pirâmide etária e escolaridade por estado (PR #54) | `DemographyState::ages`, `schooling` | por estado; vão com ele |
| Comunidades de 1925 por estado | `data/scenario/1925/communities.ron` | dado estático por estado |

### Precisa ser refeito, repartido ou criado

| O quê | Onde | Regra |
|---|---|---|
| Dono do estado | `Region::market` | o novo dono |
| Metrópole ou colônia | `Region::colony` | transferência: mantém, salvo se a operação disser (anexação de metrópole vizinha vira metrópole); secessão: o país novo nasce sem colônias, tudo vira metrópole |
| Vizinhas do mesmo mercado | `Region::neighbours` | recalculadas, para os dois donos, do grafo de fronteiras terrestres do mapa (`StateDef::neighbours`), que passa a viver nas regras (`Rules`), fora do mundo salvo |
| Preços, ofertas, demandas, razões do mercado | `Market::price` e vizinhos | país novo copia os do antigo dono; a semana seguinte fecha o mercado dele sozinha |
| Fundo de investimento privado | `Market::pool` | reparte por **w** (é lucro retido das empresas daqueles estados) |
| Tesouro (caixa) | `Market::treasury` | fica com o antigo dono (caixa do Estado que continua); país novo nasce com zero e toma emprestado na semana |
| Produtividade do país e por grupo | `Market::tfp`, `tech_tfp` | copiadas |
| Fila de obras | `Market::queue`, `construction` | as obras nos estados que saem passam para a fila do novo dono com os pontos que faltam; a obra pública passa a ser paga pelo novo Tesouro; `construction` (bens ainda a comprar) reparte pela parcela dos pontos que mudaram |
| PIB do ano | `gdp_running`, `gdp_last_year` | repartido por **w** (é fluxo, não conserva, mas é base de razões de dívida e de imposto) |
| Funcionalismo | `gov_workers` | recontado no mês seguinte |
| Orçamento | `Market::budget` | regras (alíquotas, ajuste, prioridades) copiadas; contas da semana zeradas; `revenue_avg` × **w** |
| Lei de migração e efeitos das leis | `Market::laws` | migração copiada; efeitos reescritos pela política no dia seguinte |
| Moeda, banco central | `Money` (nível de preços, inflação, câmbio, taxa, autonomia) | país novo nasce com moeda própria e os números do antigo dono (decisão 2) |
| Dívida pública | `Money::debt_home`, `debt_bank`, `debt_abroad`, `debt_fx`, `cost_*` | decisão 1; o que passa sai do antigo dono na mesma quantia (soma mundial igual) |
| Créditos no exterior | `Money::foreign_assets` | poupança aplicada fora: reparte por **p** (é das famílias) |
| Calotes e exclusão | `defaults`, `default_history`, `excluded_until` | país novo nasce limpo; transferência não mexe |
| Leis em vigor | `PoliticsState::laws` | país novo: decisão das leis abaixo; quem recebe território aplica as suas; quem recebe a primeira colônia ganha as leis coloniais do antigo dono (as que valiam ali) |
| Alvos das leis dirigidas | `PoliticsState::targets` | país novo: vazio; o resto, sem mudança |
| Peso dos grupos de interesse | `PoliticsState::clout` | país novo copia; recalculado no mês seguinte pelos pops |
| Movimentos | `PoliticsState::movements` | país novo: os do antigo dono no escopo que valia ali (o colonial vira metropolitano), com o de independência zerado (venceu); antigo dono: o movimento colonial perde o apoio na parcela de recrutas que saiu |
| Legitimidade | `PoliticsState::legitimacy` | país novo: 1.000 (refeita no fim do ano); antigo dono: sem mudança |
| Pedidos de lei pendentes, registro de mudanças | `pending`, `changes` | intocados; o registro de fronteiras é próprio |
| Contexto de imposto | `PoliticsState::taxes` | país novo copia; refeito no mês |
| Lugares de personagem | `leaders`, `MovementState::leader` | vazios até a fase 7 |
| Pesquisa | `ResearchState::stage`, `progress`, `focus`, `points`, `effects` | país novo herda (decisão 6); `firsts` é mundial e não muda |
| Linha de país | `GameWorld::countries` (`CountryState`) | etiqueta nova; os números de 1925 do cenário ficam zerados |
| Escolha do jogador | `GameWorld::player` | decisão 4 |
| Série anual | `Economy::history` (`YearRecord` por mercado) | intocada; o país novo começa a sua no ano seguinte |
| Diplomacia: organizações, tratados, regime monetário, tarifa | `diplomacy.rs` (dado, fora do tick) | quando entrar no tick (fase 4): o país novo não herda tratado nem assento; quem morre sai de todos; o regime monetário do país novo é o do antigo dono até decisão própria |
| Zonas marítimas e estreitos | `sea.rs`, controle pelos donos das margens | já derivado do dono do estado na hora; nada a guardar |
| Forças de 1925 | `forces.rs` (dado) | quando entrar no tick: unidades ficam com quem as mantém; guarnição nos estados que saem passa ao país novo (fase 5) |

### A demografia do PR #54

Ela guarda por estado (pirâmide, escolaridade), o que vai junto sem trabalho, e por **território**
(`demography::TerritoryId`: metrópole ou colônias de um mercado, com `new(market, colony)`,
`of(&Region)`, `market()`, `colony()` e `count(markets)`; a operação usa só esse tipo, nunca a
aritmética do índice), o que precisa de regra:

- `territories` (fatos fixos: latitude, longitude, família linguística, cultura principal): ganha
  as entradas do país novo (`TerritoryId::count` cresce com os mercados) e é recalculada para os
  territórios que mudaram (`demography::territories` já calcula do mapa e das comunidades).
- `vital` por território: o país novo começa com os números do território de onde saiu.
- `diaspora` é guardada por (território de origem, território de destino, cultura), não por estado.
  - **Como destino:** a parcela que vai para o novo dono é a da **população urbana** dos estados
    que mudam sobre a do território, que é onde a demografia põe os imigrantes (regra proposta pelo
    thread da demografia).
  - **Como origem:** a mesma regra, pela população urbana e rural da cultura nos estados movidos
    (comunidades por estado); sem gente da cultura nos estados movidos, a origem não muda.
  - Repartição em `Fixed`, resto de arredondamento com o antigo dono: ninguém some (teste de
    conservação das pessoas na diáspora).
- `homes` (minorias com rota própria por território) se refazem das comunidades dos estados
  movidos, para os dois donos.
- `waves` abertas que saem de ou vão para o território: terminam com uma variante nova
  (`WaveEnd::Border`) e reabrem no ciclo seguinte se a pressão continuar.
- As leis `immigration` e `emigration` lidas em `Demography::migration_laws` já são por país.

A parte B é escrita contra essa API, sem depender do tipo enquanto o #54 não entra na `main`.

### O cliente

Hoje o cliente lê o dono **do cenário**, uma vez (`bf-client/src/world.rs`: `Province::owner`,
`State::owner`, `Country::states`; `map/mod.rs`: `owner_of`, campos de distância e rótulos; textura
de donos em `map/gpu.rs`). Nome (`country-<TAG>` em `assets/i18n/*/countries.ftl`), bandeira
(`assets/flags/<TAG>.png`) e cor vêm da etiqueta e do `CountryDef`.

Para não quebrar: a cada leitura mensal (`World::live`), comparar `Region::market` e `colony` com o
último visto; se mudou, refazer `owner_of`, a tabela de donos da GPU, os campos de distância e os
rótulos, e as listas `Country::states`. O `CountryDef` do país novo vem do catálogo de países
possíveis (seção 3). O que o thread de interface vai precisar ler está na seção 7.

## 2. As operações

Quatro operações, todas sobre **estados inteiros** (decisão 5), todas determinísticas, todas
disparadas por um comando que só enfileira (`GameCommand::Borders`) e executadas por um sistema
próprio (`borders`), que tem as regras (grafo do mapa, catálogo, árvore, leis). O comando não tem
acesso às regras; por isso não executa ele mesmo, como `SetLaw`.

```
Transfer  { from, to, states, colony: Option<bool> }          estados entre dois países que existem
Secede    { from, states, tag, overlord: Option<tag> }        estados viram país novo (ou renascido),
                                                              independente ou súdito
Annex     { from, into, colony: bool }                        um país deixa de existir
Status    { tag, overlord: Option<tag> }                      súdito vira soberano ou o contrário

toda operação, termos opcionais (decisões 1 e 6):
  debt:       [ { amount, debtor, creditor, currency } ]      dívida transferida ou criada por acordo
  techniques: [ { tech, from, to, stage, people } ]           técnica levada (paz) ou roubada (espionagem)
```

Renomear (Pérsia → Irã, URSS → Rússia) não é operação de fronteira: é a etiqueta de exibição
(`display`) do país, que o catálogo e a fase 7 trocam. Fica de fora daqui.

### Transferência

Cessão, anexação parcial, devolução. Os estados mudam de mercado; o resto segue a tabela da
auditoria. Dinheiro: o `pool` reparte por **w**, `foreign_assets` por **p**; o Tesouro e a dívida
ficam com quem cede (o Estado que perde território não deixa de dever; a paz da fase 5 pode pôr a
dívida na mesa como exigência). Leis: as de quem recebe. Pesquisa: a de quem recebe. Fábricas: vão
junto, com o método que têm, mesmo que quem recebe não saiba construí-lo (operar não é produzir,
`research.pt-BR.md`).

### Secessão ou independência

Um conjunto de estados vira país novo. É a colônia que se emancipa e, com vários herdeiros, a
partilha da Índia e a dissolução da URSS e da Iugoslávia (uma secessão por herdeiro; o que sobra
continua sendo o antigo dono).

| Item | Regra |
|---|---|
| Etiqueta, nome, cor, bandeira, capital | do catálogo de países possíveis; fora dele, a regra da seção 3 |
| Mercado | novo, no fim da tabela, com preços e produtividade do antigo dono |
| Tesouro | zero |
| Dívida | decisão 1 |
| Moeda | própria, com os números do antigo dono (decisão 2) |
| Leis | o modelo (`template`) do catálogo; sem ele, os grupos de economia que valiam no território (os da metrópole, que já valiam nas colônias) e, nos outros grupos, o modelo `new_state` (a definir em `laws.ron` na parte B: sufrágio restrito, liberdades parciais, nenhuma lei colonial) |
| Forma de governo | do catálogo; sem ele, `presidential_republic` |
| Tecnologia | decisão 6 |
| Fábricas de dono estrangeiro | hoje não existem; quando existirem (`foreign_capital.rs`, fase 4) ficam com o dono; o país novo decide pela lei `foreign_capital` se expropria, e a expropriação entra na memória (`expropriation_premium`) como qualquer outra |
| População e diáspora | vão com os estados; diáspora como na auditoria |
| Tratados e organizações | nenhum; entra pelas regras da fase 4 |
| Placar | o país novo tem série própria com a etiqueta ISO do país moderno (seção 4) |

**Renascimento:** se a etiqueta já existe como lápide, o país volta no mesmo índice, com o
mercado zerado e as regras de país novo. Não há memória do Estado anterior além da etiqueta.

### Anexação ou união total

Um país deixa de existir: Áustria em 1938, os bálticos em 1940, a reunificação alemã, o Vietnã em
1976, o Iêmen em 1990. É uma transferência de todos os estados mais:

- **Tesouro e dívida** passam inteiros a quem anexa (sucessão de Estado: o caso alemão de 1990);
  a dívida em moeda própria do anexado vira dívida em moeda de quem anexa, ao câmbio do dia.
- **Pool** e **créditos no exterior** passam inteiros.
- O país vira lápide: mercado sem regiões, linhas de política e pesquisa congeladas, fora dos
  sistemas (eles já toleram mercado vazio? teste na parte B; se não, o sistema pula lápide).
- O jogador que era esse país: decisão 4.

União de iguais (Hejaz e Négede em 1932, Tanganica e Zanzibar em 1964) é anexação mais troca de
nome do que fica.

### Divisão por ocupação

Alemanha e Coreia em 1945, Áustria até 1955. **Não precisa de operação própria agora.** Na
referência histórica a zona é registrada como `occupier` na secessão que cria o Estado do
pós-guerra (RFA, RDA, as duas Coreias). A ocupação militar em si é controle, não soberania, e
pertence à guerra (fase 5: estados ocupados, governo militar, exigências da paz); quando existir,
a paz poderá terminar numa secessão com ocupante, que é uma secessão cujo país novo nasce com um
`Status` de súdito do ocupante.

### Conservação

Em toda operação, antes e depois, somados sobre o mundo: população, poupança dos pops, `pool`,
`treasury`, dívida em cada forma (em unidades reais, ao câmbio do dia), `foreign_assets`, pessoas
na diáspora. Teste na parte B: igualdade exata em `Fixed`, com o resto de arredondamento atribuído
ao antigo dono.

### De onde vem a mudança (gatilhos)

Neste trabalho as operações existem e são disparáveis por comando. Os gatilhos ficam desenhados,
cada um na sua fase:

| Gatilho | Fase | Como chama a operação |
|---|---|---|
| Movimento de independência com causa medida | 3 (**parte C deste trabalho**) | `independence` de uma unidade colonial passa de um limite de mobilização e a metrópole não o reprime nem responde: `Secede` |
| Tratado (cessão, compra, devolução, união) | 4 | o tratado assinado executa `Transfer` ou `Annex` na entrada em vigor |
| Paz depois de guerra | 5 | exigência territorial aceita: `Transfer`, `Secede` com ocupante, ou `Annex` |
| Entrada histórica | 7 | marco da entrada é um dos três acima com condição; nunca a operação seca |
| Jogador | já | decisão 3 |

## 3. Países que ainda não existem

Arquivo `data/borders/candidates.ron`: catálogo de países possíveis, os que a história produziu de
1925 a 2025 e que não estão no cenário.

```
(
    tag: "NGA",
    wikidata: "Q1033",
    color: (0, 135, 81),
    capital_lon_lat: (3.3792, 6.5244),
    flag: Some("NGA"),             // assets/flags/NGA.png, ATTRIBUTION.md
    laws: Some("new_state"),       // modelo de data/scenario/1925/laws.ron
    government: "parliamentary_republic",
    states: ["NGA-WESTERN", "NGA-EASTERN", ...],   // núcleo: estados que a história lhe deu
    source: "...",
)
```

- **Nome** em `assets/i18n/{en,pt-BR}/countries.ftl` (`country-NGA`, `.article`, `-capital`), como
  os de 1925.
- **Bandeira** só de domínio público ou licença livre, pelo mesmo `tools/flags/fetch.py`, numa
  lista própria (`tools/flags/flags_new.csv`, com a revisão do Commons fixada por SHA-1 e a licença
  conferida a cada rodada); a atribuição vai para `assets/flags/ATTRIBUTION.md`.
- **Núcleo** (`states`): de `data/history/borders.ron` quando a história fez o país; senão, os
  estados de 1925 cuja maior parte da área está no país moderno (a mesma conta do placar,
  `state_countries` em `tools/history/scorecard.py`).
- **Cor** distinta das vizinhas no mapa de 1925 e de 2025, escolhida na geração do catálogo.

**O que a história não produziu** (o jogador ou um movimento separa um pedaço que nunca foi país):

1. Se os estados que saem batem com o núcleo de um candidato em mais da metade da população, usa
   o candidato.
2. Senão, um país genérico: etiqueta `X00` a `X99` em ordem de criação; nome pelo estado mais
   populoso do conjunto (`"{state}"`, com o artigo do idioma), capital no centro desse estado,
   cor derivada da do antigo dono por regra fixa, bandeira genérica desenhada pelo cliente (três
   faixas nas cores do país, sem arte de terceiros). O jogador poderá renomear (interface, depois).

## 4. Referência histórica e placar

`data/history/borders.ron`: as mudanças de soberania de 1925 a 2025 na resolução dos estados do
mapa, uma linha por operação, com data, tipo (`Transfer`, `Secession`, `Annexation`, `Status`,
`Rename`), de, para, estados, estados mudados só em parte, ocupante, item do Wikidata e fonte.
Mudança menor que um estado fica de fora e anotada (`partial`).

**Como o placar passa a comparar** depois que as unidades mudam:

- **Unidade de 1925 fixa por estados.** O bench já grava a série de cada um dos 870 estados. A
  unidade `GBR/colonies` passa a ser a soma dos estados que eram colônias britânicas em 1925, seja
  qual for o dono hoje. A comparação de população e PIB que já existe continua idêntica, com ou sem
  mudança de fronteira (no mundo sem mudanças dá os mesmos números de hoje).
- **País atual contra país moderno.** Os países novos têm etiqueta ISO do país moderno, então a
  série deles (PIB, população, impostos, dívida, inflação, que só existem por país) se compara
  direto com a referência do país moderno, a partir do ano em que os dois existem.
- **Soberania.** Uma tabela nova: para cada linha de `borders.ron`, se aconteceu na simulação,
  quando (adiantada ou atrasada em anos), ou não; e o contrário, mudanças simuladas que a história
  não teve. Casamento por (tipo, de, para) e pela sobreposição de estados (mais da metade da
  população de 1925 em comum).
- `history_mapping.rs` passa a exigir também que toda etiqueta de `candidates.ron` tenha linha em
  `mapping.csv`.

## 5. Desempenho e determinismo

- O sistema `borders` é diário e não faz nada sem pedido pendente: custo zero na rodada sem
  operação. Roda depois dos outros no dia (fila de pedidos aplicada antes da semana seguinte).
- O estado novo (`GameWorld::borders`: pedidos pendentes, registro de mudanças, estatuto de
  súdito) só entra no hash quando não está vazio; **a rodada sem nenhuma operação dá o mesmo hash
  da `main`.**
- O grafo de vizinhança fica nas regras (carregado do mapa), não no mundo salvo.
- Teste de 100 anos com roteiro de operações em datas fixas (só no teste): mesmo hash com 1 e 2
  threads e depois de salvar e recarregar no meio.

## 6. Decisões do dono (decididas em 2026-11-17)

As seis recomendações foram aceitas como estavam, com quatro acréscimos (marcados). Direção geral
do dono no mesmo dia: funcionalidade antes de equilíbrio. A operação se julga por funcionar e
conservar (população, dinheiro, dívida, estoques, plantas; soma mundial igual antes e depois), por
determinismo de 100 anos, por save antigo carregando e por CPU, não por célula de país no placar;
o equilíbrio fino fica para depois da fase 6.

1. **Dívida.** Padrão por tipo de operação: colônia que se emancipa nasce sem dívida pública e a
   metrópole fica com a dívida inteira; secessão de metrópole reparte toda a dívida por **w**;
   anexação total passa tudo; transferência de estados não mexe na dívida.
   **Acréscimo: dívida criada por acordo.** Toda operação aceita um termo opcional `debt`, uma
   lista de linhas de dívida a criar ou transferir. Cobre a paz com reparação de guerra (como a
   de 1919), a independência que nasce devendo ao antigo dono (a dívida da independência do Haiti
   é o caso extremo; as colônias que herdaram empréstimos coloniais, o caso comum) e o acordo de
   reconhecimento. Dois usos, combinados com o thread dos tratados (`docs/treaties.pt-BR.md`,
   seção 5):
   - **dívida de mercado que muda de devedor** (`DebtTerm::Market`: quanto, de quem para quem):
     fica em `Money` (`debt_home`, `debt_bank`, `debt_abroad`, `debt_fx`), sai de cada detentor em
     proporção; é da operação de fronteira;
   - **dívida criada entre Estados** (`DebtTerm::Agreement`, quando o contrato dos tratados
     entrar): uma linha do **livro nomeado de dívida entre Estados** dos tratados, fonte da
     verdade (devedor, credor, moeda, principal, juro, calendário, teto de transferência,
     garantia). A operação só chama `treaty::ledger_create`; o crédito do credor é a soma do livro
     (`treaty::claims_of`), nunca um campo guardado à parte. Na anexação e na secessão a operação
     chama `treaty::ledger_on_annex` e `treaty::ledger_on_secede`, que os tratados escrevem.

   A soma mundial fecha com as duas partes: dívida de mercado e `foreign_assets` em `Money`, e o
   livro, em que dívida e crédito são iguais por construção (teste).
2. **Moeda.** Moeda própria na hora, com nível de preços, inflação, expectativa e câmbio do antigo
   dono no dia (nada salta). A união monetária entra com a moeda comum da fase 4.
3. **O jogador liberta ou cria país do próprio território**, pelo mesmo comando das operações:
   colônia ou estado próprio vira país **independente ou súdito** do jogador. Tirar território de
   outro só por tratado ou paz. Recusas testadas: estado alheio, estado que não existe, libertar
   todos os estados do próprio país, etiqueta viva.
4. **O jogador anexado continua**, e **acréscimo: o jogador troca de país a qualquer momento.**
   - Derrotado por anexação ou por revolta, escolhe outro país, inclusive o que nasceu da revolta.
   - Fora de qualquer operação, troca quando quiser: começar com a URSS, libertar uma república e
     passar a jogar com ela; começar com o Brasil, libertar São Paulo e jogar com São Paulo; jogar
     como súdito e sair do controle do suserano.
   - **Estado de sessão, fora do hash.** Quem joga com qual país é do jogador, não do mundo: a
     simulação não lê a escolha (os países do jogador e da IA seguem as mesmas regras), então a
     troca não muda o hash. A sessão guarda o mapa emissor → país; o save grava esse mapa no
     cabeçalho, ao lado do registro de comandos; o comando de troca entra no registro (o replay
     mostra quem jogava com quem e quando) mas não muda o mundo. O `GameWorld::player` dos saves
     antigos é lido uma vez na carga como a escolha do emissor local e deixa de ser escrito
     (continua no hash enquanto existir, com o valor da primeira escolha, para os saves antigos
     carregarem e conferirem). No multiplayer futuro, cada emissor tem a sua entrada; dois
     jogadores no mesmo país é decisão do servidor, não da simulação.
   - **Súdito.** O país criado como súdito guarda o suserano (`borders::Subject`: suserano, tipo
     da sujeição, desde quando), lido do cenário para os súditos de 1925 (`countries.ron`,
     `Status::Subject`). O ponto de leitura para romper é `GameWorld::overlord_of(país)`; a regra
     de quando o súdito rompe (força, legitimidade, movimento de independência, guerra) é da
     diplomacia (fase 4). A operação `Status` muda o vínculo; romper é uma `Status` com suserano
     vazio.
5. **Granularidade.** Só estado inteiro. A operação recusa estado repetido ou que não existe; o
   que é menor que um estado fica em `partial` na referência.
6. **Herança tecnológica.** O país novo herda os estágios do antigo dono limitados a Protótipo,
   salvo as técnicas usadas por plantas que existem nos seus estados, que ficam no estágio do
   antigo dono; o progresso das limitadas zera. A colônia que vira país herda, assim, o que a
   metrópole sabe e o que a colônia já opera, sem herdar a indústria da metrópole. (Enquanto o
   estágio colonial de `economy.pt-BR.md`, "Colônias: salário e técnica", estiver estacionado, a
   base é o estágio do país; quando entrar, a base passa a ser o estágio colonial do antigo dono.)
   **Acréscimo: técnicas transferidas por evento.** Toda operação aceita um termo opcional
   `techniques: Vec<TechniqueTerm>` (técnica, de quem, para quem, estágio a que chega, e se o
   doador perde gente: o estágio dele não cai, mas o progresso da próxima etapa recua na parte
   levada). Não é usado agora; os usos desenhados:
   - **Paz (fase 5):** o vencedor leva cientistas, engenheiros e projetos (a Operação Paperclip,
     os especialistas alemães levados para a URSS). A exigência "técnicas" entra na mesa como as
     outras; aceita, vira o termo, com as técnicas em que o derrotado está acima do vencedor.
   - **Espionagem (fase 4):** os soviéticos e a bomba. Uma ação diplomática com custo e risco
     medidos (relação, contraespionagem do alvo); quando dá certo, um termo de uma técnica com o
     espião subindo um estágio, nunca acima do estágio do alvo. Fica fora da operação de
     fronteira: a espionagem chama só a parte do termo, sem estados.

## 7. O que a interface vai precisar ler

Para o thread de interface, sem tela nova aqui:

- dono e estatuto (metrópole ou colônia) de cada estado: `Region::market`, `Region::colony`, a
  cada leitura mensal;
- países vivos e lápides, e a linha de cada país novo (etiqueta, `CountryDef` do catálogo);
- o registro de mudanças (`GameWorld::borders.changes`: data, operação, de, para, estados, gatilho)
  para o diário e para a lente "fronteiras" (mapa de 1925 contra o de agora);
- o movimento de independência por unidade colonial (parte C): apoio, pressão, a condição mais
  fraca, e o limite que dispara a secessão.

## 8. Implementação (parte B)

Código em `crates/bf-sim/src/borders/op.rs`; testes em `crates/bf-sim/tests/borders_ops.rs` e
`borders_conservation.rs`.

- **Comandos.** `GameCommand::Borders { op }` enfileira qualquer operação (testes, ferramentas e,
  depois, tratados e paz). `GameCommand::Liberate { by, states, tag, subject }` é o do jogador:
  `by` liberta estados seus como país independente ou súdito seu. Quem pode emitir o comando por
  `by` é assunto da sessão (decisão 4); a simulação confere só que os estados são de `by` e que
  `by` fica com pelo menos um.
- **Sistema `borders`**, diário e último do dia. Sem pedido pendente, não faz nada. Com pedido, a
  operação é conferida inteira antes de qualquer mudança; recusada, entra em
  `GameWorld::borders.refused` com o motivo e nada muda.
- **Operações:** `Transfer`, `Secede` (com `overlord` opcional), `Annex`, `Status` e `Terms` (só
  os termos, para um acordo sem território). Cada uma aceita `Terms { debt, techniques }`.
- **Etiqueta do país libertado** sem etiqueta dada: a do catálogo cujo núcleo tem mais da metade
  da população dos estados; senão `X00`, `X01`… (`op::tag_for`).
- **Leis do país novo:** as do antigo dono sem as coloniais; o modelo do catálogo
  (`Candidate::laws`) fica para quando o catálogo tiver modelos. Quem recebe a primeira colônia
  ganha as leis coloniais de quem a cedeu.
- **Exército do país novo** (chave `born_volunteers`, desligada; decisão LM1 do dono, 2026-12-23): quem nasce de uma
  separação, por acordo ou revolta, começa com `volunteer_army` em vez da conscrição do antigo dono, que o país
  novo ainda não tem como aplicar. A lei sobe pelo caminho de todos: a IA pede a seguinte se o impulso militar
  passa do limite (`ai_mobilise`, com os anos seguidos de `law_by_years`). Os herdeiros de um país que acaba
  (`Dissolve`) ficam com a lei dele, porque ficam com o exército. A regra só fixa a lei no nascimento: um país que
  já nasceu, em save antigo, não muda.
- **Pesos:** **w** é a renda da semana dos pops dos estados que saem sobre a do país; **p**, a
  população.
- **Demografia:** a diáspora reparte como na seção 1. Quem estava no exterior e passou a morar no
  próprio país (origem e destino viraram o mesmo território) volta para casa e é contado em
  `ChangeRecord::repatriated`. As ondas abertas dos territórios mudados terminam com
  `WaveEnd::Border`, e os fatos dos territórios são recalculados.
- **Súditos:** `BorderRules::overlord_of(world, país)` lê o suserano. Até a primeira operação ele
  vem do cenário; depois, de `GameWorld::borders.subjects`. A operação `Status` só registra a
  mudança. Quem decide quando o súdito sai é a regra dos tratados, por negociação cláusula a
  cláusula ou por denúncia, que só vale quando a pressão de saída passa o controle do suserano
  (decisão do dono de 2026-11-17).
- **Reconhecimento** (decisão do dono de 2026-11-17): o país novo nasce reconhecido só por quem
  assinou a criação dele. `Secede` leva a lista `signatories`, e ao libertar o próprio território
  o antigo dono é o signatário. Os pares que não se reconhecem ficam com os tratados.
- **Hash:** o estado de fronteiras só entra no hash depois da primeira operação ou recusa. Teste:
  meio ano com e sem o sistema dá o mesmo hash.
- **Conservação** (`borders::Totals`): pessoas, poupança, fundo, Tesouro, as quatro dívidas de
  mercado, créditos no exterior, diáspora (mais os repatriados), níveis de planta e obras na fila.
  Igualdade exata antes e depois de cada operação nos testes.
- **Save antigo:** o postcard não aceita campo faltando no fim; `game::decode_world` completa com estado vazio o snapshot escrito antes do campo `borders` (teste).
- **Determinismo:** campanha com libertação, anexação e independência dá o mesmo hash com 1 e 2
  threads e com save e load no meio.

### Onde ficam as ações (decisão do dono de 2026-11-17)

Libertar território e jogar com outro país não são decisões comuns. Um fluxo de um toque ocupa
espaço na tela e deixa o jogador fazer isso sem querer. Por isso:

- **O painel do país só informa.** Mostra os súditos, mas não tem botão de fronteira.
- **Libertar território é uma decisão da janela de Agendas (J)**, seção "Decisões" no topo da
  lista (`bf-client/src/screens/liberate.rs`).
  - O jogador escolhe o que libertar: um país do catálogo cujo território é dele (só a parte que
    ele tem) ou um estado só. Escolhe também se sai independente ou súdito.
  - Antes de confirmar, vê o que sai do país: pessoas, níveis de fábricas e fazendas, parte do
    fundo, dívida que vai junto. Como súdito, vê também o que o país novo cede e recebe pelo
    feixe de cláusulas.
  - A confirmação é um passo próprio ("Revisar a decisão", depois "Confirmar a libertação"). Tudo
    tem dica de tecla e texto nos dois idiomas.
  - As opções e os números vêm de `borders::op::liberation_options` e `borders::op::preview`,
    lidos na thread da simulação uma vez por mês e quando as fronteiras ou o jogador mudam.
- **Jogar com outro país fica fora do jogo em andamento**, na tela de Campanhas: menu "…" da
  campanha → "Jogar com outro país" (`screens::saves::MenuItem::PlayOther`, id
  `saves.menu.play_other`). Antes de confirmar uma libertação, o jogo grava um ponto de
  restauração (`restore_point_before(Reason::Liberate)`).
  - Abre a escolha de país (`screens::pick::State::switching`) com as fronteiras e os números do
    próprio save, e grava a escolha na campanha.
  - Ao abrir a campanha, o jogo emite `GameCommand::SwitchCountry` se a escolha difere da sessão.
- **Quando é necessária, a escolha aparece sozinha.** Se o país do jogador deixa de existir
  (anexado, ou derrotado por uma revolta), o jogo salva e abre a mesma escolha.

## 9. Rodada de 100 anos com a história aplicada por data (só para exercitar as operações)

`bf-bench --game --borders-history` aplica `data/history/borders.ron` nas datas reais. É desligada
por padrão e não é a rodada de referência: na fase 7 a história acontece por condição, não por
data. Antes de enviar cada operação, o bench a roda numa cópia do mundo e compara as somas
(`borders::Totals`). `tools/history/borders.py` compara colônias e metrópoles por década contra a
rodada sem mudanças, pelas unidades de 1925 fixas por estados.

Rodada de 101 anos, semente 1925, 2 threads, contra a `main` 7c43500:

- **Operações:** 260 mudanças da referência submetidas, 253 aplicadas, 7 recusadas e nenhuma que
  mude as somas.
  - Cinco das recusas são dissoluções em que o último herdeiro leva todos os estados que restam
    (Tchecoslováquia em 1939 e em 1993, Federação do Mali, Iugoslávia); a operação recusa
    esvaziar um país por secessão. As outras duas são a Sérvia e Montenegro, que não nasceu por
    causa da recusa iugoslava.
  - A dissolução precisa de uma operação própria: `Dissolve`, abaixo.
- **Determinismo:** mesmo hash com 1 e 2 threads; salvar em 1975 e recarregar dá o mesmo hash
  final.
- **Placar**, comparado pela faixa de reembaralhamento de `noise.py compare`:

| 2025 (PIB de 2022) | sem mudanças | com mudanças |
|---|---|---|
| Erro log. médio do PIB por habitante | 1,09 | 0,90 |
| Correlação de ranking do PIB por habitante | 0,53 | 0,61 |
| Erro log. médio da população | 0,52 | 0,55 |
| PIB mundial, simulado/real | 0,87 | 0,73 |

| PIB por habitante, simulado/real | 1975 | 2025 |
|---|---|---|
| Colônias britânicas | 2,28 → 1,53 | 2,13 → 0,75 |
| Colônias americanas (Filipinas) | 2,05 → 1,37 | 3,69 → 1,19 |
| Colônias francesas | 2,62 → 1,99 | 2,26 → 1,85 |
| Congo Belga | 3,06 → 2,00 | 3,78 → 3,08 |
| Colônias portuguesas | 1,24 → 1,36 | 0,52 → 0,86 |
| Metrópole britânica | 1,52 → 1,49 | 1,89 → 1,24 |
| Metrópole holandesa | 1,30 → 1,20 | 1,47 → 1,09 |
| Metrópole japonesa | 0,98 → 0,79 | 1,22 → 1,10 |

O excesso de PIB por habitante das colônias, estudado em `economy.pt-BR.md` ("Colônias: salário e
técnica"), cai pela metade ou mais quando a colônia vira país. A técnica fica no teto da decisão
6, e a colônia sai do fundo e dos métodos da metrópole. As metrópoles também se aproximam do
real, porque perdem a renda colonial.

O PIB mundial cai 15 %: melhor até 2005, pior depois.

Fora da faixa de ruído ficam 1.323 dos 3.196 números (734 mais perto do real, 541 mais longe).
É uma mudança de mundo, não de ajuste. Nada aqui é calibração: o equilíbrio fino fica para depois
da fase 6.

## 10. Dissolução

`Operation::Dissolve { from, heirs, terms }`: o país `from` deixa de existir e todos os estados
dele se repartem entre herdeiros novos ou renascidos (`Heir { tag, states, overlord }`). Casos: a
Tchecoslováquia de 1993, a Iugoslávia de 1992, a Federação do Mali.

- **Conferência:** cada estado de `from` vai para exatamente um herdeiro. Os herdeiros não podem
  estar vivos nem se repetir.
- **Divisão:** Tesouro, fundo, PIB do ano e dívida (as quatro formas) se repartem pelo **w** de
  cada herdeiro; os créditos no exterior, pela população. Cada herdeiro, em ordem, leva a sua
  parte do que sobrou, e o último leva tudo o que resta: a soma fecha sem perda de arredondamento
  (teste).
- **Livro de dívida entre Estados (#101):** as linhas do país dissolvido, como devedor e como
  credor, passam inteiras ao herdeiro de maior **w**, que continua o país (como a Rússia em 1991).
  Repartir uma linha entre herdeiros cria linhas novas, e isso fica com os tratados.
- **Súditos:** os do país dissolvido ficam livres.
- **Quem chama:** os tratados e a paz, nunca o jogador. A decisão "Libertar território" continua
  sem poder esvaziar o próprio país.

No bench (`--borders-history`), três linhas da referência viram outras operações:
- linha que leva tudo o que o país ainda tem e cria um país: `Dissolve` com um herdeiro;
- transferência de tudo a um país vivo: `Annex`;
- anexação a um país que ainda é lápide: `Dissolve`, com o país renascendo dela (a Eslováquia na
  Tchecoslováquia restaurada em abril de 1945, quando as terras tchecas ainda eram alemãs).

Com isso, as 260 linhas aplicam sem recusa. O teste `the_whole_reference_applies_and_conserves`
aplica a referência inteira sobre o mundo de 1925, sem simular, e confere as somas a cada linha.

## 11. Parte C: independência por movimento (desenho; decisões I1 a I5 tomadas em 2026-11-17)

O primeiro gatilho de mudança de fronteira com causa medida (seção 2, "De onde vem a mudança"):
o movimento `independence` da política (fase 3) passa de um limiar numa colônia, a metrópole cede
ou recusa, e a operação de fronteira acontece, por acordo ou por revolta. Hoje o movimento cresce e
nunca vence (`politics.pt-BR.md`, "pedem fronteira e guerra"); esta parte fecha essa ponta.

### Como é na vida real, e se a diferença importa

- **A pressão cresce por décadas, não num dia.** O Congresso Nacional Indiano nasce em 1885 e a
  independência vem em 1947; na Costa do Ouro, o movimento de massa de Nkrumah vai de 1949 a 1957.
  O jogo já tem isso: o apoio do movimento sobe `growth × pressão` por ano e cai pela meia-vida de
  60 anos sem causa (`data/politics/movements.ron`). **Importa:** o limiar tem de ler o estoque
  acumulado (a mobilização), não a pressão do mês.
- **A metrópole concede aos poucos antes de soltar.** O Reino Unido deu à Índia as leis de 1919 e
  1935 (conselhos eleitos, autonomia nas províncias) antes da partilha; a França passou da União
  Francesa (1946) à lei-quadro de 1956 (sufrágio universal e conselhos nos territórios), à
  Comunidade de 1958 e às independências de 1960. Os domínios brancos passaram por governo
  responsável e domínio antes do Estatuto de Westminster (1931). **Importa, e o jogo já tem a
  peça:** a lei `trusteeship` do grupo `colonial_rule` dá `colonial_self_rule` 500, acima do teto
  400 da causa do movimento; conceder a lei tira a causa, e o apoio só decai devagar. A concessão
  ganha tempo, não apaga o movimento. O degrau intermediário de fronteira é o **súdito** (domínio,
  protetorado, Estado associado): a operação `Secede` com suserano.
- **Guerra quando a metrópole recusa.** Indochina (1946–1954), Indonésia (1945–1949), Argélia
  (1954–1962), as colônias portuguesas (1961–1974). Recusar adia e encarece; quase nunca impede
  por muito tempo depois de 1945, e o custo da guerra colonial cai sobre a metrópole (em Portugal,
  derrubou o regime em 1974). **Importa:** sem a guerra (fase 5), a revolta não pode ser uma
  batalha; ela é o fim medido da recusa (decisão I3).
- **Não é coorte, é onda com causa.** As independências se concentram de 1945 a 1975 porque a
  causa se acumula (alfabetização de uma elite, discriminação, exclusão do governo) e porque as
  metrópoles saem enfraquecidas da guerra. O teste pergunta se a onda aparece sem data forçada.

### A unidade que se separa

Hoje o movimento é um só por país, sobre todas as suas colônias juntas (`Among::Colonies`). Para
separar território, o jogo precisa saber **qual** colônia: a unidade é o **candidato** de
`data/borders/candidates.ron` cujo núcleo são regiões coloniais de um só dono (a Nigéria dentro do
Império Britânico), mais o país súdito, que já é país (o Raj, o Iraque).

- **Decisão I1 (onde mora o movimento).** Recomendação: o movimento de independência passa a ser
  medido **por unidade**, com a mesma causa medida na gente da unidade (alfabetização,
  discriminação, governo próprio). Um estado novo por unidade colonial: apoio, pressão e condição
  mais fraca, no `GameWorld` (degrau de versão do save). O movimento por país continua sendo a
  soma, para a legitimidade da metrópole. Alternativa: manter um movimento por país e, no limiar,
  separar a unidade de maior mobilização; mais barato, mas a Índia e a Gâmbia sobem juntas.
- **Fora de candidato:** regiões coloniais sem candidato que as contenha seguem a regra da seção 3
  (país genérico), agrupadas pelo estado.

### O que acontece no limiar

Duas marcas na **mobilização** da unidade (apoio × recrutas ÷ população), lidas no mês:

| Marca | O que abre |
|---|---|
| **Exigência** (`demand`) | a metrópole responde: concede governo próprio (a lei `trusteeship`), solta como súdito (domínio ou Estado associado), solta independente por acordo, ou recusa |
| **Revolta** (`revolt`), acima da exigência | se a metrópole recusou e a mobilização continuou subindo: a unidade se separa sem acordo |

- **Quem responde.** A IA da metrópole (até a fase 6, por regra medida, decisão I4); o jogador
  recebe uma decisão rara em Agendas, com as quatro saídas, o preço de cada uma à vista e ponto de
  restauração antes, como "Libertar território".
- **Por acordo** (cede): um tratado de independência com cláusulas, pela ponte do
  `treaty_exec`: `ReleaseCountry` (com o feixe de súdito, quando sai como domínio), reconhecimento
  pela metrópole, e as cláusulas que a mesa puser: `ColonialPlants` (C6b), `Debt` (a dívida da
  independência, decisão 1), base militar. Sem cláusula de fábricas, vale C6a.
- **Por revolta** (recusa): `Secede` sem acordo e sem reconhecimento da metrópole. As fábricas
  seguem C6c (camada sem garantia, estatização na hora se o país nasce com capital fechado); a
  terra, C6d. A metrópole ganha a causa e a perda de legitimidade do movimento sem resposta.
  Quando a guerra existir (fase 5), a revolta vira guerra colonial, e o resultado da paz decide.
- **Depois do súdito.** O domínio pode romper pela mesma regra, com o movimento medido nas suas
  leis (o súdito já é país), por uma operação `Status` com suserano vazio.

### O custo internacional de segurar colônia (acréscimo do dono à I4)

O dono lembrou que depois da Segunda Guerra ter colônias foi ficando menos aceitável, e que hoje é
motivo de descrédito, e pediu que isso fosse conferido. A conferência sustenta a ideia, com duas
partes de origem diferente:

| Período | O que pesou | Fonte |
|---|---|---|
| 1945 | A Carta da ONU traz a autodeterminação (art. 1(2)) e, para os territórios não autônomos, o dever de relatar e o interesse dos habitantes acima de tudo (art. 73). Pedia relatório, não independência | [Carta](https://en.wikisource.org/wiki/Charter_of_the_United_Nations), [cap. XI](https://en.wikipedia.org/wiki/Chapter_XI_of_the_United_Nations_Charter) |
| 1948–1956 | As superpotências impõem custo material em casos pontuais: os EUA ameaçam suspender o Plano Marshall à Holanda pela Indonésia (1948–49); em Suez, os EUA pressionam a libra e negam petróleo até a retirada, e a URSS ameaça | [Operação Kraai](https://en.wikipedia.org/wiki/Operation_Kraai), [Suez](https://en.wikipedia.org/wiki/Suez_Crisis) |
| 1960 em diante | A ONU cresce de 51 membros (1945) para 99 (fim de 1960, 17 admitidos naquele ano, 16 africanos) e 127 (1970). A Resolução 1514 passa por 89–0–9 (abstenções: Austrália, Bélgica, República Dominicana, França, Portugal, Espanha, África do Sul, Reino Unido, EUA); o comitê de descolonização nasce em 1961 (res. 1654) | [1514](https://en.wikipedia.org/wiki/Declaration_on_the_Granting_of_Independence_to_Colonial_Countries_and_Peoples), [ampliação da ONU](https://en.wikipedia.org/wiki/Enlargement_of_the_United_Nations), [Comitê dos 24](https://en.wikipedia.org/wiki/Special_Committee_on_Decolonization) |
| 1963–1974 | Portugal isolado na Assembleia, mas a res. 180 do Conselho (1963) só pede que não se vendam armas, com França, Reino Unido e EUA abstendo; aliados da OTAN continuam vendendo. A Rodésia leva as primeiras sanções obrigatórias da ONU (res. 232, 1966; 253, 1968), furadas pela África do Sul e por Portugal | [res. 180](https://en.wikipedia.org/wiki/United_Nations_Security_Council_Resolution_180), [guerra colonial](https://en.wikipedia.org/wiki/Portuguese_Colonial_War), [res. 232](https://en.wikipedia.org/wiki/United_Nations_Security_Council_Resolution_232), [UDI](https://en.wikipedia.org/wiki/Rhodesia%27s_Unilateral_Declaration_of_Independence) |
| hoje | Chagos, sem consentimento local: parecer da Corte Internacional de 2019 e a res. 73/295 (116–6–56). O acordo Reino Unido–Maurício foi assinado em 2025 mas não está em vigor. Malvinas (99,8 % no referendo de 2013) e Gibraltar (1967) ficam por consentimento local; continuam na lista do comitê, com custo concentrado no país que reivindica | [Chagos](https://en.wikipedia.org/wiki/Chagos_Archipelago_sovereignty_dispute), [73/295](https://en.wikipedia.org/wiki/United_Nations_General_Assembly_Resolution_73/295), [Malvinas 2013](https://en.wikipedia.org/wiki/2013_Falkland_Islands_sovereignty_referendum), [Gibraltar 1967](https://en.wikipedia.org/wiki/Gibraltar_sovereignty_referendum,_1967) |

- **Correção ao que se costuma dizer:** não há fonte aberta para uma maioria afro-asiática absoluta
  em 1960; os 43 coautores afro-asiáticos da 1514 eram 43 de 99. A maioria anticolonial somava os
  afro-asiáticos, a América Latina e o bloco soviético.
- **Superpotência ou maioria?** As duas, com papéis diferentes. O custo **material** que forçou
  recuo veio das superpotências, quando elas quiseram (Indonésia, Suez). O custo de **reputação**
  cresceu com a maioria da ONU, isolou Portugal e a Rodésia, mas sem as potências e sem fechar os
  vizinhos custou pouco em dinheiro. Strang (1991) acha que o ritmo da descolonização varia com o
  tempo histórico e quase nada com a idade da colônia, e liga isso à potência hegemônica, ao
  discurso anticolonial e à difusão dentro e entre impérios
  ([resumo](https://academic.oup.com/isq/article-abstract/35/4/429/1797453)): sustenta o contágio,
  mas não mede o efeito do número de Estados.
- **Consentimento local reduz muito o descrédito** (Malvinas, Gibraltar); o que sobra é do país
  que reivindica.

**Como entra no jogo, sem data.** A conta da I4 ganha a linha **custo internacional**, medida no
mês, em duas partes que já existem no jogo:

1. **Postura anticolonial de cada país** (0 a 1000‰), de coisas que o mundo sabe: nasceu de uma
   independência (o registro de mudanças de fronteira), não tem colônias, as leis coloniais que
   tem, e a afinidade com os que nasceram de independência. Valores de desenho em
   `data/borders/independence.ron`.
2. **Reputação:** a cada ano que a metrópole segura uma colônia com movimento ativo, perde boa
   vontade com cada país anticolonial, na proporção da postura dele, do peso dele (a parte do PIB
   mundial) e da mobilização da colônia. Com teto. A soma cresce sozinha à medida que nascem países
   novos: a onda acelera sem roteiro.
3. **Custo material:** não é um termo novo. É a influência que os anticoloniais já têm sobre a
   metrópole (crédito, comércio, investimento): quem depende de um credor anticolonial sente a
   pressão no assunto Dinheiro, como a Holanda em 1949 e o Reino Unido em 1956. Por isso a
   superpotência pesa muito mais do que o seu voto, sem peso especial na regra: pesa pelo tamanho
   e pelo que os outros lhe devem.
4. **Consentimento:** a colônia sem movimento de independência (apoio baixo) não gera custo; é o
   caso das Malvinas e de Gibraltar. A reivindicação de um vizinho (Argentina, Espanha, Maurício) é
   outro mecanismo, o do revisionismo.

- **Pesos (valor de desenho, a equilibrar depois da fase 6):** a reputação pelo PIB de cada país
  anticolonial, com teto por ano; o custo material só pela influência que já existe. A pesquisa
  sugeriu que uma superpotência vale de 8 a 10 vezes uma potência média no efeito material; o peso
  pelo PIB e pela dependência já dá essa ordem sem número próprio.
- **Efeitos:** a linha entra na conta da resposta da metrópole (I4); a perda de boa vontade entra
  na avaliação de proposta dos tratados com esses países, pelo mapa de influência; fica pronta para
  sanção e embargo quando a IA da fase 6 existir. A tela da metrópole mostra "custo internacional"
  na conta, com os maiores países que o pagam.

### O que lê e o que chama

| Lê | De quem |
|---|---|
| apoio e pressão do movimento `independence` por unidade | política (I1 muda o estado) |
| população e profissões das regiões da unidade | demografia |
| leis coloniais do dono e a resposta | política |
| candidatos | `candidates.ron` (seção 3) |

| Chama | Onde |
|---|---|
| `Operation::Secede` (com ou sem suserano), `Operation::Status` | fronteiras (parte B) |
| tratado de independência | uma `Proposal` com `ReleaseCountry` (e `Debt`, quando houver), por `treaty_exec::settle` e `queue` (no `main` desde o #104) |
| reconhecimento do país novo pelos signatários | `Recognition::on_new_country` (PR do reconhecimento, tratados) |
| `ColonialPlants` (C6b) | PR das cláusulas novas (tratados) |
| camada das fábricas na independência | `foreign_stakes` (C6a a C6c) |
| a lei `trusteeship` como concessão | comando de lei da política |

### Como se testa

- **A onda tem de acelerar sozinha.** Na rodada sem história, a taxa de independências por década
  sobe depois das primeiras, porque cada país novo é anticolonial e aumenta o custo de quem ainda
  segura colônia. **Regra quebrada:** o custo internacional mudar com a data e não com o número e o
  peso dos países anticoloniais; ou, num teste controlado (a mesma colônia, o mesmo movimento), a
  metrópole não conceder mais cedo quando há mais países anticoloniais; ou uma colônia sem movimento
  gerar custo.
- **Rodada de 100 anos com a história desligada** (`--borders-history` fora): quantas
  independências acontecem, por década, por acordo e por revolta, e quais. Nenhuma data forçada:
  o placar compara a onda com a referência de `data/history/borders.ron` (1945–1975) como
  dependência anotada, nunca como meta. Se a onda não vier, a pergunta é qual condição da causa
  segurou, que o movimento já nomeia (`weakest`).
- Uma unidade com a causa forçada passa a exigência e a metrópole responde no mês; com a recusa
  e a mobilização acima da revolta, a unidade se separa; conceder `trusteeship` tira a causa e o
  apoio passa a cair.
- Conservação (população, dinheiro, dívida, plantas) antes e depois de cada separação, como na
  parte B; determinismo de 100 anos com troca de threads; save antigo carregando; CPU de 10 anos.

**Quanto custa:** um teste mensal por unidade colonial (cerca de cem), e uma operação de fronteira
por independência.

### Decisões do dono (decididas em 2026-11-17: as cinco como recomendado)

| Código | Pergunta | Decidido | Alternativa recusada |
|---|---|---|---|
| I1 | Onde mora o movimento | por unidade colonial (candidato), somado no país | um por país; separa a unidade mais mobilizada |
| I2 | As marcas | exigência e revolta na mobilização da unidade, valores de desenho em `data/borders/independence.ron`, a equilibrar depois da fase 6 | só uma marca (revolta) e nenhuma negociação |
| I3 | Revolta antes da guerra | a revolta separa a unidade sem acordo quando a recusa continua, até a fase 5 trazer a guerra colonial | revolta dormente até a fase 5; até lá, só independência por acordo |
| I4 | Como a IA da metrópole responde | por conta medida: o custo de segurar (legitimidade perdida pelo movimento sem resposta, a fração do orçamento em repressão) contra o valor da colônia (receita colonial, fábricas, colonos); concede o degrau mais barato que tira a causa | sempre concede na exigência (onda limpa, sem guerra) |
| I5 | O degrau do domínio | soltar como súdito é uma das saídas, com o feixe `dominion` ou `associated` | só independência plena |

As fábricas (C6a a C6e), a dívida (decisão 1) e o reconhecimento já estão decididos; esta parte só
os chama.

### Implementação (parte C, primeira entrega)

- **Unidades:** cada candidato de `candidates.ron` sem fim (`ended`) e com estados, cujos estados
  presentes são em mais da metade da população colônia de um só dono. Um estado entra numa unidade
  só (a primeira do arquivo). Regiões coloniais fora de unidade continuam só no movimento do país;
  o país súdito rompe pela regra "Depois do súdito", numa entrega seguinte.
- **Estado no mundo:** `GameWorld::independence` (unidades com dono, movimento e a exigência em
  aberto; registro das independências), salvo e no hash só quando não está vazio. Versão do mundo:
  a próxima livre.
- **Quando:** todo 2 de janeiro, depois de a política mover os movimentos do país no dia 1.
- **Regras e valores de desenho:** `data/borders/independence.ron`. A chave é
  `game::Switches::independence`, desligada por padrão: desligada, o hash de 101 anos é o da
  `main`. Fica em `data/rules.ron`; no bench, `--rule independence` liga. Ligar no jogo é um PR
  separado.
- **Jogador metrópole:** a exigência fica em aberto no mundo; o comando
  `GameCommand::AnswerDemand { unit, answer }` responde; sem resposta no prazo, conta como recusa.

**Sinais de regra quebrada, declarados antes da rodada:**
1. uma independência sem exigência registrada antes, ou com a mobilização da unidade abaixo da
   marca;
2. uma revolta sem recusa antes, ou com a mobilização abaixo da marca da revolta;
3. uma colônia sem movimento (apoio zero) gerando custo internacional;
4. o custo internacional dependendo da data e não do número e do peso dos anticoloniais (teste
   controlado: mais anticoloniais, concessão mais cedo);
5. a onda não acelerando: na rodada sem história, a taxa por década depois das primeiras
   independências não é maior que antes;
6. conservação quebrada (população, dinheiro, dívida, plantas) em qualquer separação;
7. o hash com `enabled: false` diferente do da `main`.

### Ligar a regra (RD1): estudo da onda sobre o `main` `39dffe86` (rascunho, 2026-12-04)

O estudo de 2026-11-18 e as decisões I1 a I3 ficaram no branch `feat/independence-on`, que foi
fechado sem entrar. Lá estão a I1 no commit `9e5f6b8a` e a I2 em andamento, sem teste, no
`cc2844c0`. Este estudo refaz a rodada no `main` de hoje, que tem a regra da primeira entrega
(limite da causa `colonial_self_rule` `AtMost(400)`) e as fases 5 e 6.

**Como foi rodado.**
- 101 anos, perfil cheio de 65 chaves (`performance.pt-BR.md`), que **já inclui `independence`**,
  contra o mesmo perfil sem ela (64 chaves).
- Data hash `5896489077d49509`.
- Cada perfil rodou duas vezes:
  - com 2 threads, `--check-determinism` e save em 1975;
  - com 1 thread e `BF_SYSTEMS=1`, para o custo.
- O placar de eventos veio do `--events-out` da H0 (#532), aplicado só no `bf-bench` de uma cópia
  do `main`, sem commit.

**Neutralidade e determinismo.**

| perfil | hash de 101 anos | 1 contra 2 threads | save e recarga em 1975 |
|---|---|---|---|
| 65 chaves | `b69a83dc` (o de referência) | igual | igual |
| 64 chaves | `ce289bcc` | igual | igual |

**A onda: 9 independências, todas por acordo, de 1936 a 1956. Sobram 74 unidades.**

| Unidade | Dono | Simulada | Referência (Wikidata) | Diferença |
|---|---|---|---|---|
| PRK | JAP | 1936-01-02 | 1948-09-09 | 12 anos cedo |
| COD | BEL | 1940-01-02 | 1960-06-30 | 20 anos cedo |
| ISR | GBR | 1943-01-02 | 1948-05-14 | 5 anos cedo |
| MUS | GBR | 1943-01-02 | 1968-03-12 | 25 anos cedo |
| LBN | FRA | 1946-01-02 | 1943-11-22 | 2 anos tarde |
| NAM | SAF | 1948-01-02 | 1990-03-21 | 42 anos cedo |
| SUR | NLD | 1949-01-02 | 1975-11-25 | 26 anos cedo |
| LBY | ITA | 1951-01-02 | 1951-12-24 | no ano |
| STP | POR | 1956-01-02 | 1975-07-12 | 19 anos cedo |

- No placar da H0, a camada Wikidata fica com 3 no prazo e 6 cedo. Das 140 perguntas de
  independência, 131 ficam sem resposta.
- **O governo próprio apaga a causa.** As 10 unidades mais mobilizadas no fim têm todas a
  condição mais fraca na posição 1 (`colonial_self_rule` no máximo 400). É o mesmo diagnóstico
  de 2026-11-18. A I1, decidida pelo dono, não está no `main`.
- **Cedo demais.** Quem sai são unidades pequenas, ou de donos pequenos, entre 1936 e 1956:
  Namíbia, Maurício, Suriname, São Tomé, Congo. A metrópole concede no primeiro pedido.
- **Revolta: nenhuma.** A guerra colonial do `main` (`war/colonial.rs`) lê o registro `Revolt`,
  mas nenhum registro desses aparece.

**O que quebra.**
- **País que some:** nenhum. Em 2025 são 93 países contra 83: as 9 independências e o CSR, que
  nasce da guerra civil chinesa.
- **Guerras.**
  - Crises e guerras são as mesmas até 1942. Depois, são 20 crises e 16 guerras com a regra,
    contra 13 e 7 sem ela.
  - Com a regra:
    - China contra Japão a cada 5 anos, de 1962 a 1987 (sem a regra, só 1972);
    - guerra civil na China em 1992 e 1994, contra o CSR, lida como guerra colonial;
    - China contra Tibete e Mongólia de 1996 a 2003.
  - Nenhuma tem país novo ou colônia de lado nenhum: é o caminho que se afasta.
  - A crise China–Japão a cada 5 anos aparece nos dois perfis.
- **Economia em 2025, com a regra contra sem ela.**
  - PIB mundial −6,2 % (88 430 contra 94 133 bilhões); população −0,8 %; técnicas 149 contra 160.
  - Donos de colônia −14 % no PIB do país (BEL −39 %, USA −34,5 %, SAF −15,5 %); os outros
    −1,5 % (TUR −90 %, CHN +13 %).
  - **A Bélgica perde 23 % do PIB de uma vez em 1940**, com o Congo, e a metrópole fica 12 %
    abaixo em 2025. A população da metrópole fica 26 % abaixo: a imigração segue o PIB.
  - **EUA e Turquia não perdem colônia.** Entram numa estagnação longa: os EUA ficam parados de
    1965 a 2000, com deflação e a dívida pública de 15 % para 51 % do PIB; a Turquia, de 1950
    a 2000.
  - A armadilha não é da independência. Nos dois perfis, de 21 a 26 países passam 25 anos
    crescendo menos de 25 % no total. A regra muda quem cai nela: com a regra entram USA, TUR,
    IRL e CZE; sai a GER.

**Custo.** 101 anos com 1 thread:

| | com a regra | sem a regra |
|---|---|---|
| simulação | 222,5 s | 208,6 s (+6,7 %) |
| parede por década | 19,7 a 23,1 s | 19,8 a 21,3 s |
| `influence` | 3,45 ms por mês | 0,69 ms (orçamento: 8 ms) |
| `independence` | 24,4 µs por dia, a mais lenta 12,8 ms | — |
| `economy-week` | — | +4,3 % com a regra |

A correção de custo da `influence` do commit `9e5f6b8a` não é mais necessária para ficar no
orçamento.

**O que precisa mudar para ligar `independence` no padrão**, na ordem. Toda regra nova vai atrás
de chave própria, desligada e neutra:

1. **I1 no `main`.** O limite da causa passa a 400 + alfabetização × 500 por mil, como no commit
   `9e5f6b8a`, atrás de uma chave nova. Teste: Costa do Ouro com governo próprio em 1951 segue com
   pressão.
2. **I2, tipos de vínculo.** O `colonial_bonds.ron` e o `SubjectKind::Integrated`, com save novo.
   O `cc2844c0` nunca foi testado, então precisa ser refeito sobre o `main`.
3. **Por que a metrópole concede cedo.** Conferir a conta da metrópole (preço da legitimidade,
   custo internacional, `colonial_value`) nas cinco unidades que saem 19 a 42 anos cedo. Se o
   valor da colônia pequena é quase zero, ceder é sempre a resposta. Estudo antes de regra.
4. **A revolta e a guerra (I3, opção A).** Com a I1 a onda volta a crescer, e então se mede se a
   conta da metrópole com `colonial_cost` chega a recusar e se a guerra colonial abre. Em
   2026-11-18 nunca houve revolta.
5. **A perda de PIB.** Em 2026-11-18, com a I1 e as 83 unidades, o PIB mundial caiu 17 %. Aqui
   caiu 6 %, com 9 unidades, quase tudo de EUA e Turquia. As hipóteses, em ordem:
   1. o país novo nasce com a técnica limitada e sem fundo;
   2. as plantas da metrópole na colônia (C6a a C6c; `foreign_contract`, fora do perfil cheio);
   3. a demanda dos países novos.
   - A armadilha de estagnação dos dois perfis é do `main` (confiança e dívida); passa para a
     calibração.
   - Para separar as duas coisas, falta o PIB por país no fim, inclusive dos países novos.
6. **Placar.** As 140 perguntas de independência da H0 entram com a HR12a.

Nada disso muda o padrão; `independence` continua desligada em `data/rules.ron`.

**Item 1 feito: a I1 atrás da chave `self_rule_literacy`** (desligada; lida só com
`independence`). O limite da condição `colonial_self_rule` da causa passa a 400 +
alfabetização × `self_rule_per_literacy` (500 por mil, em `data/borders/independence.ron`), por
unidade e por comunidade. Teste: com governo próprio (500) e um quinto lendo, a causa continua;
onde ninguém lê, não há causa (`self_rule_slows_and_does_not_end`).

**Rodada da I1** (101 anos; perfil cheio de 65 chaves mais `self_rule_literacy`, contra as 65).

| | 65 chaves | 65 + I1 |
|---|---|---|
| hash de 101 anos | `b69a83dc` | `4489d9b7` |
| 1 contra 2 threads, save e recarga em 1975 | iguais | iguais |
| independências | 9 | 83 (79 por acordo, 4 como domínio) |
| revoltas | 0 | 0 |
| unidades no fim | 74 | 0 |

Com a chave desligada, o hash de 10 anos é `71d55cda`, o do `main`.

| Década | História | 65 + I1 |
|---|---|---|
| 1930 | 0 | 5 |
| 1940 | 10 | 9 |
| 1950 | 8 | 26 |
| 1960 | 39 | 14 |
| 1970 | 20 | 10 |
| 1980 | 4 | 7 |
| 1990 | 2 | 4 |
| 2000 | 0 | 3 |
| 2010 | 0 | 5 |

- **A onda volta**, a mesma de 2026-11-18. As 83 unidades se separam, com o pico na década de
  1950 e não na de 1960.
  - A mediana fica 5 anos cedo: 12 unidades a até 5 anos da data, 31 mais de 10 anos cedo e 25
    mais de 10 anos tarde.
  - Cedo: Namíbia (1948 contra 1990), Brunei (1951 contra 1984), Belize, Samoa, Suriname, Vanuatu,
    Salomão e Maurício, todas 25 anos ou mais cedo.
  - Tarde: Indonésia (1995 contra 1945), Filipinas (2004 contra 1946), e Chade, Benim, Burkina
    Faso e Níger, de 54 a 58 anos tarde.
  - No placar da H0, a camada Wikidata vai de 3 no prazo, 6 cedo e 131 sem resposta para 13 no
    prazo, 39 cedo, 31 tarde e 57 sem resposta.
- **Nenhuma revolta e nenhuma guerra colonial.** A metrópole sempre concede, de modo que a I3
  (guerra colonial) não é exercida.
- **Guerras: 20 contra 16.** A China declara guerra ao Japão a cada 5 anos, 16 vezes de 1947 a
  2022 (com 65 chaves, 5 vezes). O laço de crise China–Japão a cada 5 anos está nos dois perfis
  e é da guerra, não da independência; fica com o thread da guerra.
- **PIB em 2025**, pelo `history.json`, contra o perfil sem `independence` (64 chaves):
  - PIB mundial −4,0 % (com 65 chaves, −6,2 %).
  - Os 83 países novos somam 14 % do PIB mundial.
  - No mesmo território de 1925, as metrópoles dos donos perdem 5,0 % e as colônias 6,9 %. A
    queda do PIB dos donos contado por país (−31,5 %) é quase toda a colônia que sai da conta.
  - **A Holanda quebra:** a metrópole perde 35 % do PIB em 1995, quando a Indonésia sai, e não se
    recupera. Fica 74 % abaixo em 2025, e a população 47 % abaixo, porque a imigração para. É o
    mesmo sinal da queda de 17 % de 2026-11-18, agora num caso isolado e fácil de seguir.
  - A Turquia, que não tem colônia, fica 91 % abaixo: a armadilha de estagnação do `main`, como
    no estudo.
- **Custo:** 101 anos com 1 thread vão de 218,4 para 315,5 s de simulação (+44 %).
  - O tempo de parede por década sobe com o número de países: de 19,7 s em 1935 para 49,3 s em
    2025, contra 21,5 s sem a I1.
  - `economy-week` vai de 26,5 para 38,2 ms por semana (166 mercados contra 93).
  - `influence` vai de 3,46 para 4,69 ms por mês em média, e a execução mais lenta leva 36 ms.
  - `independence` gasta 14,8 µs por dia.
  - É o custo de 83 países a mais, não da regra; mesmo assim, passa do orçamento de 5 % e tem de
    ser tratado antes de ligar no padrão.

**Antes da I2:**
1. Achar a causa da quebra da Holanda em 1995. É o melhor caso para separar as três hipóteses da
   perda de PIB.
2. Estudar o custo de 83 mercados novos no `economy-week`.
3. Entender por que a metrópole nunca recusa, para que a I3 aconteça.

A I2 (tipos de vínculo) muda o tempo de cada unidade, não esses três pontos.

### A quebra holandesa de 1995 (estudo, 2026-12-04)

Com a I1, a metrópole holandesa perde 39 % do PIB no ano em que a Indonésia sai (1995) e 49 % em
cinco anos. A calibração (#554) confirmou que, sem a I1, o PIB holandês sobe sem parar de 1985 a
2025, com ou sem capital estrangeiro. A quebra vem da saída da colônia.

**O tamanho da colônia no mercado.** Em 1993, a Indonésia era dois terços do mercado holandês:
1 064 de 1 602 bilhões, e 245 milhões de pessoas contra 19.

**Uma rodada por hipótese.** Todas usam 101 anos, as 65 chaves mais a I1. Os diagnósticos são
neutros e não entram: o branch `study/nld-1995` (`0e28f9b4`) traz `diag_secede_debt`,
`diag_secede_trade` e a sonda `tests/probe_nld.rs`. Com eles desligados, o hash de 10 anos é
`71d55cda` e o de 101 anos, `4489d9b7`, iguais aos de antes. Cada diagnóstico muda o caminho, e a
data da saída muda junto; por isso cada rodada é medida em torno da sua própria data.

| Rodada | A Indonésia sai | PIB da metrópole no 1º ano | Depois | Dívida pública da Holanda |
|---|---|---|---|---|
| base | 1995 | −39 % | −49 % em 5 anos | 0,22 → 1,04 do PIB |
| dívida repartida pela renda (`diag_secede_debt`) | 1979 | −28 % | −40 % em 2 anos | 0,18 → 0,24 |
| comércio com a ex-colônia como doméstico (`diag_secede_trade`) | 1997 | −19 % | −35 % em 2 anos | 0,20 → 0,69 |
| fábricas da colônia com a metrópole (`foreign_contract`) | 2001 | −22 % | −11 % em 5 anos | 0,22 → 0,72 |

- **Dívida: não é a causa.** Com a dívida repartida, ela fica baixa e a quebra vem do mesmo jeito.
  A dívida inteira com a metrópole só piora o quadro: vai de 0,22 a 1,04 do PIB. Na história, a
  Indonésia assumiu 4,3 bilhões de florins na Mesa Redonda de 1949, uma escolha de regra à parte.
- **Comércio dos bens comerciáveis: metade do primeiro ano.** Tratar o par como mercado doméstico
  divide a queda inicial por dois, mas não a evita.
- **Fábricas: amortecem.** Com as plantas da colônia ainda da metrópole, a renda delas volta para
  casa e a metrópole se recupera em cinco anos.
- **Imigração: é efeito.** Os fluxos entre países para a metrópole somam 1,8 milhão de 1995 a 2025
  no perfil sem independência. A população dela, porém, vai de 19,5 para 35,5 milhões: quase
  tudo é migração interna da Indonésia, dentro do mesmo mercado. Com a independência essa
  migração para; os "−47 % de população" medem a base inflada, não a quebra.

**A causa, pela sonda da semana.** O jogo foi salvo em 1994-11 e o mercado holandês foi lido semana
a semana.

| Semana | Utilização das plantas da metrópole | Renda semanal da metrópole | Empregados na metrópole |
|---|---|---|---|
| 1994-12-27 | 0,842 | 6,69 bilhões | 7 578 534 |
| 1995-01-10 | 0,665 | 5,27 bilhões | 7 616 650 |
| 1995-01-31 | 0,623 | 5,04 bilhões | 7 616 650 |

A renda cai 21 % numa semana, sem mudar o emprego: as plantas da metrópole perdem a venda.

| Bem | Comerciável? | Valor da oferta, perda por semana | Demanda do mercado (milhões), antes → depois |
|---|---|---|---|
| serviços | não | 7,1 bilhões | 10,2 → 2,8 |
| transporte | não (local) | 1,6 bilhão | — |
| finanças | não | 1,6 bilhão | 2,9 → 0,9 |
| madeira | sim | 1,4 bilhão | — |
| construção | não | 1,4 bilhão | — |
| eletricidade (rede nacional) | não | 0,6 bilhão | — |

Os bens não comerciáveis somam a demanda de todo o mercado, colônia de ultramar incluída. As
plantas de serviços, finanças e construção de Amsterdã atendiam a demanda de Java como se fosse
da rua ao lado. Na separação, esses bens não cruzam a fronteira, e a metrópole perde de uma vez
quase três quartos dos compradores. O diagnóstico de comércio não alcança esses bens, e por isso
só cobre a metade comerciável.

O mesmo desenho explica o resto:
- a migração interna sem fronteira, que inflava a base;
- a eletricidade, que com a rede nacional liga a Holanda a Java;
- o tamanho do choque, que cresce com o peso da colônia no mercado: a Bélgica, com o Congo, perdia
  23 % no primeiro estudo.

**O que mudar** (conta minha; cada item é regra nova atrás de chave, neutra, e precisa de
decisão):
1. **Os não comerciáveis por parte do mercado.** Serviços, finanças, construção, telecomunicações,
   transporte e eletricidade passam a fechar a conta entre a metrópole e as colônias de cada
   mercado separadamente; os comerciáveis seguem como hoje. Assim a separação não tira demanda
   que a metrópole nunca deveria ter atendido. Como muda a economia colonial de 1925, precisa
   da conferência do placar de números.
2. **Comércio preferencial depois da separação**, por exemplo as preferências da Commonwealth e a
   zona do franco: o par fica com a tarifa e o frete reduzidos por um prazo. Resolve a metade
   comerciável.
3. **Dívida na separação:** ou como hoje, ou uma parte pela renda, como na Mesa Redonda. É escolha
   de desenho; não muda a quebra.
4. **Migração interna** entre a metrópole e a colônia do mesmo mercado com a distância da
   migração entre países.

O item 1 é a causa; os itens 2 a 4 são acabamento.

### Os não comerciáveis por parte do mercado (NLD1, 2026-12-04)

O dono decidiu o item 1 de "O que mudar": "recomendadas em todas". A chave é
`split_nontradeables`, desligada e neutra.

**A regra** (`econ::split`). Cada mercado com colônia tem duas partes: os estados da metrópole e
os das colônias. Serviços, finanças, construção, telecomunicações e a eletricidade da rede
nacional (`split: true` em `goods.ron`) passam a fechar a conta em cada parte:
- a demanda dos estados da parte encontra primeiro a oferta da própria parte, ao preço da parte;
- o que sobra serve os compradores sem estado (as compras do Estado, a manutenção, as obras),
  como nos bens locais;
- o preço de cada parte também sente a demanda desses compradores na semana anterior, rateada
  pela oferta das partes. Na falta, a oferta da parte vai pro rata aos estados e a essa fatia,
  como o mercado repartia;
- o transporte já fecha estado por estado e fica como está;
- um mercado sem colônia fecha como antes.

O estado fica em `GameWorld::split_goods` (save 76; o 75 lê sem ele). Os estados veem os
números da própria parte em `local::View::with_split`. Nenhum valor novo de desenho.

**Uma correção no caminho.** A primeira versão dava a cada parte só a demanda dos seus estados. A
construção quase não tem demanda de estado (quem compra são as obras), e o preço da parte ia ao
piso de 25 %. Todas as metrópoles coloniais perdiam um quarto do PIB em 1926: o PIB do mundo de
2025 caía de 91 para 48 tri, e a Alemanha, sem colônia, ficava igual. Com a demanda dos
compradores sem estado no preço da parte, a sonda semanal dos EUA de 1925 a 1926 segue a base, e
o Estado volta a receber 82 % dos serviços que pede, como na base.

**Medida.** 101 anos, com as 65 chaves mais a I1, no main `f216e9c9`, data hash
`245670163d1ba9a5`. Desligada, o padrão de 10 anos fica em `71d55cda` e a base de 101 anos dá
`4479e4e7`. Ligada, 10 anos dão `2017a7ec`, iguais com 1 e 2 threads e com o save recarregado,
e 101 anos dão `dc9ae7f8`. A Indonésia sai em 1979 na base e em 1980 com a chave.

A queda de −72 % do estudo é a do PIB do mercado inteiro, que perde a colônia na separação. A
quebra da metrópole se lê na parte da metrópole (PIB em bilhões):

| Holanda, metrópole | ano antes | ano da saída | ano seguinte | 1985 |
|---|---|---|---|---|
| base | 338 (1978) | 272 (−20 %) | 220 (−35 % em 2 anos) | 273 |
| com a chave | 355 (1979) | 305 (−14 %) | 284 (−20 % em 2 anos) | 328 |

| | base | com a chave | referência |
|---|---|---|---|
| PIB da Holanda em 2000 / 2025 (bilhões) | 527 / 914 | 612 / 1 035 | — |
| população da metrópole em 1995 / 2025 (milhões) | 15,4 / 15,5 | 17,0 / 17,6 | 15,5 / 17,7 (Maddison, 2025 = 2022) |
| PIB do mundo em 2025 (tri) | 91,1 | 90,1 | 133,4 |
| erro log. pop / PIB / PIB pc em 2025 | 0,52 / 0,90 / 0,69 | 0,51 / 0,92 / 0,73 | |
| correlação de ranking do PIB pc em 2025 | 0,64 | 0,59 | |

- **A quebra da metrópole cai quase à metade:** −20 % em dois anos, contra −35 %. A Holanda se
  recupera mais depressa: em 1985 está 20 % acima da base. O resto da queda vem dos compradores
  sem estado, cujo orçamento (impostos, poupança, obras) ainda soma o da colônia, e da metade
  comerciável, que a NLD2 trata.
- **A população da metrópole fica perto da real** em 2025 (17,6 contra 17,7 milhões).
- **O placar do mundo em 2025 piora:** o erro do PIB por habitante vai de 0,69 para 0,73 e a
  correlação de ranking de 0,64 para 0,59. Até 1995 o placar fica igual (0,65 → 0,66; ranking
  0,70 nos dois). As metrópoles perdem de 2 a 6 % do PIB em 2025 (EUA −5 %, Japão −6 %), e a
  Alemanha ganha 4 %. A causa da piora no fim não foi medida.

A chave fica desligada até a etapa de calibração decidir, como o dono pediu ("na calibração,
conferido no placar").

### Os compradores sem estado por parte (NLD1b, 2026-12-04)

Pedido do orquestrador depois da NLD1: as compras do Estado, as obras e a manutenção ainda
somavam a colônia. A chave filha é `split_state_buyers`, desligada e neutra, lida só com
`split_nontradeables`. É chave à parte porque muda o hash da NLD1 ligada.

**A regra** (`econ::split::clear`, versão de 2026-12-05).
- A demanda desses compradores na semana anterior se reparte entre a metrópole e as colônias
  pela renda do povo de cada parte, e não mais pela oferta: os impostos e a poupança da colônia
  pesam no preço da colônia.
- Eles compram da sobra das duas partes juntas, como na NLD1.
- Nenhum valor novo de desenho.

A primeira versão tinha também a regra da sobra: cada parte só oferecia a eles a própria fatia, e
o que sobrava além dela ficava sem venda. Era ela que custava às metrópoles de 6 a 8 % (abaixo,
"A causa da perda das metrópoles"), e saiu junto com o cuidado da primeira semana, que só existia
por causa dela.

**Medida** (versão de 2026-12-05). 101 anos com o cheio + I1 + `construction_loop_fix` + NLD1,
contra o mesmo sem a NLD1b. Desligada, o padrão de 10 anos fica em `71d55cda`. Ligada, 10 anos dão
`f101c709`, iguais com 1 e 4 threads e com o save recarregado, e 101 anos dão `3ad83ffc`.

| | 1950 | 1975 | 2000 | 2025 |
|---|---|---|---|---|
| PIB do mundo (tri) | 13,6 → 13,5 (−0,4 %) | 31,5 → 31,5 (−0,1 %) | 63,8 → 64,2 (+0,6 %) | 101,6 → 100,3 (−1,3 %) |
| média de 13 metrópoles | −0,4 % | −1,6 % | +1,7 % | −0,5 % |
| Reino Unido | −1,2 % | −10,2 % | −8,2 % | −7,5 % |

As 13 metrópoles são as da tabela da causa, abaixo. Só o Reino Unido fica fora do ruído de ±5 %
do estudo da NLD1; ele vai para a calibração.

**Medida da primeira versão (com a regra da sobra).** 101 anos, com as 65 chaves mais a I1, mais as duas chaves. Desligada, o padrão de
10 anos fica em `71d55cda` (data hash `e3daf4f65706709e`). Ligada com a NLD1, 10 anos dão
`d51d2b8e`, iguais com 1 e 2 threads e com o save recarregado, e 101 anos dão `ffbe3e16`. A
Indonésia sai em 1982.

| | base | NLD1 | NLD1 + NLD1b |
|---|---|---|---|
| metrópole holandesa, queda em dois anos após a saída | −35 % | −20 % | −12 % (344 → 301 bilhões) |
| PIB da Holanda em 2000 / 2025 (bilhões) | 527 / 914 | 612 / 1 035 | 639 / 1 055 |
| população da metrópole em 2025 (milhões; Maddison 17,7) | 15,5 | 17,6 | 17,5 |
| PIB do mundo em 2025 (tri) | 91,1 | 90,1 | 86,2 |
| erro log. pop / PIB / PIB pc em 2025 | 0,52 / 0,90 / 0,69 | 0,51 / 0,92 / 0,73 | 0,50 / 0,92 / 0,72 |
| correlação de ranking do PIB pc em 2025 | 0,64 | 0,59 | 0,63 |
| PIB em 2025: EUA / Japão / Alemanha (bilhões) | 17 063 / 2 642 / 2 474 | 16 230 / 2 481 / 2 584 | 14 892 / 2 163 / 2 406 |

- **A quebra da metrópole cai a um terço da base:** −12 % em dois anos.
- **O placar do mundo fica perto do da NLD1:** o ranking volta a 0,63.
- **As grandes metrópoles perdem mais do que o ruído medido no estudo da NLD1** (±5 %): os EUA
  −13 % e o Japão −18 % contra a base em 2025. A hipótese, não medida, é o atrito da regra: cada
  parte oferece só a fatia da semana anterior. Quando as obras crescem de uma semana para a
  outra, os compradores ficam curtos enquanto sobra oferta na mesma parte.

As duas chaves ficam desligadas até a etapa de calibração decidir.

**A causa da perda das metrópoles (2026-12-05, medido).** A NLD1b tem dois termos: a demanda dos
compradores sem estado repartida pela renda, e a regra da sobra, em que cada parte oferece a eles
só a própria fatia. Para separar os dois, quatro variantes rodaram 101 anos sobre o cheio + I1 +
`construction_loop_fix`, contra a NLD1 só. A tabela dá o PIB de 2025.

| | NLD1b | obra no lugar | por oferta | sobra que passa | renda sem a regra da sobra |
|---|---|---|---|---|---|
| repartição | renda | obras, o resto renda | oferta (a da NLD1) | renda | renda |
| regra da sobra | sim | sim | sim | aliviada | não |
| Reino Unido | −12,6 % | −8,9 % | −13,5 % | −8,6 % | −7,5 % |
| França | −7,3 % | −4,0 % | −6,5 % | −4,5 % | −3,4 % |
| Japão | −19,5 % | −20,6 % | −17,9 % | −25,0 % | −3,6 % |
| EUA | −11,1 % | −12,0 % | −10,2 % | −8,7 % | −1,0 % |
| Itália | −12,9 % | −8,0 % | −13,0 % | −9,9 % | −0,9 % |
| média de 13 metrópoles | −6,7 % | −6,8 % | −7,6 % | −5,9 % | −0,5 % |
| mundo | −3,4 % | −2,1 % | +0,4 % | −3,3 % | −1,3 % |

- **As 13 metrópoles** (as que tinham colônia em 1925, média simples): GBR, FRA, NLD, BEL, POR,
  ESP, ITA, JAP, USA, DEN, AUS, NZL e SAF.
- **"Obra no lugar":** a construção se reparte pelas obras de cada parte e o resto pela renda.
- **"Sobra que passa":** o que uma parte não consegue servir passa à sobra da outra.

- **A regra da sobra é a causa.** Com ela as metrópoles perdem de 6 a 8 %, seja qual for a
  repartição. Sem ela, a média fica em −0,5 % (−1,6 % em 1975), dentro do ruído de ±5 % medido no
  estudo da NLD1.
- **A repartição por renda abre a divergência no primeiro mês, mas não fica.** A sonda mensal do
  Reino Unido (1925–43) mostra o preço da construção da colônia +27 % na primeira semana dividida
  e +47 % em meados de 1925, e o da metrópole −4 a −8 %. Os níveis de construção da metrópole caem
  5 % a partir de 1927 com qualquer das repartições. No século, o que pesa é a sobra presa: a
  metrópole com oferta parada não serve as obras da própria parte acima da fatia da semana
  anterior.
- **O Reino Unido ainda perde 7,5 % sem a regra.** É o único acima do ruído; fica para a
  calibração.

Decisão do orquestrador (2026-12-05): a NLD1b fica só com a repartição pela renda, sem a regra
da sobra. A queda de 7,5 % do Reino Unido vai para a calibração.

### Comércio preferencial depois da separação (NLD2, 2026-12-04)

O dono decidiu o item 2 acima: "recomendadas em todas". A chave é `secession_trade`, desligada e
neutra. Ela precisa de `trade_gross` e `trade_by_pair`.

**A regra.** Todo mês, cada par formado pela antiga metrópole e pelo país nascido da separação
dela (`independence.history`) recebe uma preferência no equilíbrio do comércio
(`trade::secession_preferences`):
- cada um põe o outro, em cada grupo de bens, mais perto do pé do próprio produto: o viés de casa,
  sem frete nem tarifa;
- o peso é 1 na separação e cai em linha reta até 0 em 25 anos (`SECESSION_PREFERENCE_MONTHS`);
- a preferência nunca baixa o que o par já teria sem ela.

**Valor de desenho.** O prazo de 25 anos e a queda em linha reta são valores de desenho. As
preferências da Commonwealth duraram de 1932 a 1973, mas a margem delas se gastou nos anos 1950;
a zona do franco seguiu, mas a parte da França no comércio das ex-colônias caiu aos poucos. Uma
geração em linha reta é o "gradual como na vida real", sem degrau no fim.

**Medida.** 101 anos, com as 65 chaves mais a I1, no main `b182d2c7`. Com a chave desligada, o
hash de 101 anos é `25a1bb00`, igual ao do main, e o padrão de 10 anos fica em `71d55cda`. Com a
chave ligada, o hash é `245984c5`. A data da saída muda com o caminho: a Indonésia sai em 1981 sem
a chave e em 1983 com ela.

| PIB da Holanda (bilhões) | sem | com |
|---|---|---|
| ano anterior à saída | 1 043 (1980) | 1 100 (1982) |
| ano da saída | 290 (1981, −72 %) | 340 (1983, −69 %) |
| 1990 | 364 | 330 |
| 1995 | 444 | 453 |
| 2000 | 512 | 546 |

- **A queda quase não muda:** de −72 % para −69 % no ano da saída. Confirma o estudo acima: a
  causa são os bens não comerciáveis do mercado único, que a preferência não alcança.
- **A recuperação melhora um pouco:** a partir de 1996 a Holanda fica de 4 a 14 % acima.
- **O placar do mundo piora um pouco.** O erro logarítmico médio do PIB em 2025 vai de 0,87 para
  0,91, o do PIB por habitante de 0,69 para 0,72, e a correlação de ranking de 0,63 para 0,61. A
  chave mexe em todos os pares de separação, não só no holandês.

A chave fica desligada. Ligar depende do item 1, os não comerciáveis por parte do mercado, que é
a causa da quebra.

### Por que a metrópole nunca recusa (estudo, 2026-12-04)

A metrópole sem jogador recusa enquanto o custo de segurar a colônia é no máximo o valor dela
(`answer`):
- o valor é só o tributo: valor adicionado × `colonial_tribute` ÷ PIB do dono;
- o custo é a legitimidade, mais o custo internacional, mais o material.

A sonda `tests/probe_refuse.rs` (branch `study/nld-1995`, `9a0fed7e`) refaz a conta no 1º de janeiro, véspera
da resposta, para cada unidade que passa da marca do pedido. Ela usou o perfil de 65 chaves mais a
I1, de 1926 a 1990. Pega 13 dos pedidos: a unidade que passa da marca no próprio dia 2 escapa
dela. Os valores são em fração do PIB do dono por ano:

| Ano | Unidade | Tributo (o que a conta usa) | Valor completo (FN20b) | Custo internacional | Resposta |
|---|---|---|---|---|---|
| 1933 | Samoa (NZL) | 0,003 | 0,019 | 0,442 | concede |
| 1936 | Coreia do Norte (JAP) | 0,004 | 0,028 | 0,016 | recusaria com o valor completo |
| 1939 | Israel (GBR) | 0,001 | 0,005 | 0,004 | recusaria com o valor completo |
| 1940 | Congo (BEL) | 0,014 | 0,096 | 0,053 | recusaria com o valor completo |
| 1945 | Guiné Equatorial (ESP) | 0,001 | 0,005 | 0,039 | concede |
| 1946 | Líbano (FRA) | 0,000 | 0,004 | 0,007 | concede |
| 1946 | Síria (FRA) | 0,001 | 0,009 | 0,007 | recusaria com o valor completo |
| 1947 | Suriname (NLD) | 0,000 | 0,002 | 0,022 | concede |
| 1948 | Namíbia (SAF) | 0,005 | 0,033 | 0,200 | concede |
| 1951 | Líbia (ITA) | 0,001 | 0,006 | 0,019 | concede |
| 1956 | São Tomé (POR) | 0,001 | 0,003 | 0,151 | concede |
| 1961 | Indonésia (NLD) | 0,041 | 0,308 | 0,020 | recusa |
| 1961 | Papua (AUS) | 0,003 | 0,027 | 0,089 | concede |

Em todos os pedidos a legitimidade fica entre 0 e 0,001 e o custo material é zero.

**Três causas.**
1. **O custo internacional não depende do tamanho da unidade.** Cada unidade com movimento faz
   todos os países anticoloniais retirarem boa vontade, até 5 por mil do PIB de cada um, e a
   soma é dividida pelo PIB do dono. Uma ilha pequena de um dono pequeno custa uma fração enorme
   dele: Samoa custa à Nova Zelândia 44 % do PIB por ano, e São Tomé custa a Portugal 15 %. Por
   isso as colônias pequenas saem cedo.
2. **O valor conta só o tributo.** É cerca de 1/7 do valor completo da FN20b (mercado cativo e
   capital), que hoje só entra na guerra colonial. Com o valor completo, 4 dos 13 pedidos seriam
   recusados.
3. **A conta é refeita todo ano, e o custo cresce com a mobilização.** Para haver revolta, a
   recusa precisa durar até a marca de 200. Como o custo internacional cresce na mesma proporção
   da mobilização, o custo na marca da revolta é 2,5 vezes o do pedido (marca 80). Só uma colônia
   que vale mais de 2,5 vezes o custo do pedido chega à revolta.
   - Com o tributo, a Indonésia de 1961 vale 0,041 contra um custo de cerca de 0,05 na marca de
     200: concede antes da revolta.
   - Com o valor completo, 0,308, ela chegaria à revolta e à guerra colonial, como em 1945–1949.

**O que mudar** (conta minha; cada item é regra atrás de chave e pede decisão):
1. O custo internacional proporcional à gente da unidade, por exemplo pela parte da unidade na
   população colonial do mundo, e não por unidade.
2. O valor da conta passa a ser o completo da FN20b quando `colonial_value` estiver ligada; a
   guerra colonial já usa esse valor.
3. Depois de 1 e 2, medir de novo: quantas revoltas, quantas guerras coloniais (I3) e o tempo da
   onda contra a história.

### Dívida na separação (NLD3, 2026-12-04)

O dono decidiu o item 3 de "O que mudar": "recomendadas em todas". A chave é `secession_debt`,
desligada e neutra.

**A regra.** Com a chave ligada, numa separação a dívida pública da metrópole segue a renda de
todos os estados que saem, colônias incluídas: é o **w** do desenho, o mesmo da partilha do fundo
(`borders::op`, `debt_share`). Desligada, como até aqui, só os estados da metrópole levam dívida
(decisão 1), e a colônia nasce sem ela. O modelo histórico é a Mesa Redonda de 1949, em que a
Indonésia assumiu 4,3 bilhões de florins. A prévia de libertar território mostra a mesma parte.
Nenhum valor novo de desenho: a regra usa a renda medida da semana.

**Medida.** 101 anos, com as 65 chaves mais a I1, no main `ed18c4b4`. Com a chave desligada, o
hash de 101 anos é `25a1bb00`, igual ao do main, e o padrão de 10 anos fica em `71d55cda`. Com a
chave ligada, o hash é `5013c1a9`. A Indonésia sai em 1981 sem a chave e em 1979 com ela.

| Holanda | sem | com |
|---|---|---|
| PIB no ano anterior à saída (bilhões) | 1 043 (1980) | 962 (1978) |
| PIB no ano da saída | 290 (−72 %) | 250 (−74 %) |
| dívida pública depois da saída (fração do PIB) | 0,71 → 0,94 em dois anos | 0,25 → 0,29 |
| PIB em 1990 / 1995 / 2000 | 364 / 444 / 512 | 368 / 434 / 534 |
| dívida em 1990 / 2000 | 0,48 / 0,27 | 0,14 / 0,09 |

A Indonésia nasce com dívida de 0,29 do PIB e fica perto de 0,2 até 2000.

- **A dívida holandesa deixa de explodir:** fica perto de 0,25 do PIB em vez de passar de 0,9.
- **A queda do PIB não muda:** −74 % contra −72 %. Confirma o estudo: a dívida não é a causa.
- **O placar do mundo em 2025 piora pouco:** o erro logarítmico médio do PIB vai de 0,87 para 0,91,
  o do PIB por habitante de 0,69 para 0,71, e a correlação de ranking de 0,63 para 0,62.

A chave fica desligada até a etapa de calibração decidir.

### Migração entre a metrópole e a colônia pela distância (NLD4, 2026-12-04)

O dono decidiu o item 4 de "O que mudar": "recomendadas em todas". A chave é
`colony_migration_distance`, desligada e neutra.

**A regra.** A migração interna (`econ::migration::plan`) leva os camponeses sem trabalho para as
três cidades que pagam melhor no mercado. Até aqui uma cidade da metrópole atraía um javanês como
se ficasse no estado vizinho. Com a chave, a mudança entre a metrópole e uma colônia do mesmo
mercado, nos dois sentidos, é multiplicada pelo peso da distância entre os centros de população
das duas partes. O peso é o da migração entre países
(`demography::migration::distance_weight`): 1 / (1 + (d / 8 000 km)²). Nenhum valor novo de
desenho. De Amsterdã a Java são cerca de 11 400 km, e o peso fica perto de um terço (conta minha,
no teste da função).

**Medida.** 101 anos, com as 65 chaves mais a I1, no main `f216e9c9`, data hash
`dfe2349db46b88ce`. Desligada, o padrão de 10 anos fica em `71d55cda`. Ligada, 10 anos dão
`34f56721`, iguais com 1 e 2 threads e com o save recarregado. A base de 101 anos (`4479e4e7`)
rodou no binário da NLD1 com as duas chaves desligadas, que são neutras. Com a chave, o hash de
101 anos é `2e59f188`.

População da metrópole holandesa, em milhões. A referência é Maddison 2023
(`data/history/maddison.csv`):

| | 1950 | 1980 | 1995 | 2025 |
|---|---|---|---|---|
| referência (2025 = 2022) | 10,1 | 14,1 | 15,5 | 17,7 |
| sem independência, base | 11,3 | 16,0 | 19,7 | 38,8 |
| sem independência, com a chave | 8,8 | 10,4 | 11,8 | 18,3 |
| perfil inteiro, base | 11,3 | 15,7 | 15,4 | 15,5 |
| perfil inteiro, com a chave | 8,8 | 10,4 | 10,9 | 10,7 |

- **A base inflada some.** Sem independência, a Holanda deixa de ir a 38,8 milhões e fica com
  18,3 em 2025, perto dos 17,7 de 2022.
- **A chave mostra outro erro, da demografia da metrópole.** Sem a entrada de Java, a Holanda
  cresce de menos até 1995. O crescimento natural da metrópole é quase zero desde 1950: 14,9
  nascimentos e 14,9 mortes por mil em 1950, 13,3 e 14,1 em 1970. A emigração para outros
  países tira cerca de 2 por mil ao ano. A entrada de Java escondia isso. O erro vai para a fila
  de calibração; a NLD4 não mexe na demografia.
- **A Indonésia sai mais tarde, em 1988 em vez de 1979, e a quebra continua.** O PIB da Holanda
  vai de 1 161 a 258 bilhões no ano da saída (−78 %; base: de 982 a 274, −72 %). Continua a
  causa do estudo: os não comerciáveis do mercado único, que a NLD1 trata.
- **O placar do mundo em 2025 melhora um pouco.** O erro logarítmico médio da população, do PIB
  e do PIB por habitante vai de 0,52 / 0,90 / 0,69 para 0,51 / 0,87 / 0,66. A correlação de
  ranking vai de 0,64 para 0,66.

A chave fica desligada até a etapa de calibração decidir.

### MC1: uma estrada só entre a metrópole e as colônias (chave `colony_one_road`, 2026-12-23)

Decisão do dono de 2026-12-23 (MC1 = A). O jogo tem duas migrações: a interna, entre estados do
mesmo mercado (`econ::migration::plan`), e a entre territórios (`demography::migration::plan`), que
trata a metrópole e as colônias de um país como dois lugares, com distância, passagem, porta aberta
e diáspora. Quem ia da colônia para a metrópole contava nas duas, e na interna ia como quem muda
para a cidade vizinha.

**A regra.** Com a chave, a migração interna não atravessa entre a metrópole e as colônias, em
nenhum dos dois sentidos. Quem atravessa vai só pela estrada entre territórios. Cada lado escolhe
as três cidades que pagam melhor entre as suas, e a frente pioneira só ocupa estado vizinho do mesmo
lado. A regra não tem valor de desenho.

**O que muda junto.** As colônias passam a ter destinos próprios: um camponês sem trabalho que ia
para a cidade da metrópole pode ir para a melhor cidade das colônias do mesmo mercado. Um país sem
colônias não muda. O peso da distância da NLD4 fica sem uso com esta chave, porque não sobra
travessia interna para pesar.

**O que a tela já mostra.** As chegadas por estrada, de território a território, são as da migração
entre países; com a chave elas passam a contar todos os que atravessam.

### I2: governo próprio por dono e tipo de vínculo (chave `self_rule_by_bond`, 2026-12-04)

Decisão do dono de 2026-11-18: o governo próprio "depende do tipo de vínculo que os países têm entre
si". Refeito sobre o `main` a partir do `cc2844c0`, que nunca foi testado.

- **Dado:** `data/borders/colonial_bonds.ron` dá a cada uma das 83 unidades de 1925 o vínculo com
  o dono, com fonte: colônia da coroa, protetorado, mandato ou território integrado (os
  departamentos da Argélia). Um condomínio conta como protetorado. Unidade fora da lista é colônia
  da coroa. O `SubjectKind` ganha `Integrated` no fim.
- **Regra:** a resposta `SelfRule` da metrópole deixa de ser a lei `trusteeship` para todas as
  colônias. Ela vira uma concessão (dono, vínculo) em `GameWorld::self_rule_grants`, que vale
  para as unidades do dono com o mesmo vínculo. Exemplo: a *loi-cadre* de 1956 valeu para a
  África negra, mas não para a Argélia nem para os protetorados do Marrocos e da Tunísia.
  - Para a unidade com concessão, a lei de governo próprio entra no lugar da lei colonial do
    mesmo grupo, e a condição da I1 passa a ser lida com ela.
  - A lei do país continua valendo como antes.
- **Save:** versão 74. A versão 73 lê sem concessões.
- **Chave:** `self_rule_by_bond`, lida só com `independence`. Desligada, a resposta é a lei
  `trusteeship`, como antes.
- **Teste:** `independence.rs`, `self_rule_is_granted_by_bond`. A Nigéria (protetorado) recebe o
  governo próprio; Uganda (protetorado) também fica com ele; a Costa do Ouro (colônia da coroa),
  não.

**Medido (101 anos, perfil cheio + I1, `main` `c0dd5fce`, data hash `a3eefce5bf0a6588`).**
- Desligada, 10 anos dão `71d55cda`.
- Com 1 e 2 threads o resultado é igual, e o save com recarga em 1975 também.

| | base (`25a1bb00`) | + `self_rule_by_bond` (`b9109cf2`) |
|---|---|---|
| independências | 83 (78 acordo, 5 domínio) | 83 (71 acordo, 12 domínio) |
| primeira saída (quartis) | 1951 / 1960 / 1976 | 1946 / 1956 / 1974 |
| por década, de 1930 a 1960 | 5 / 10 / 25 / 13 | 4 / 26 / 19 / 6 |
| anos-unidade recusados (unidades) | 22 (só IDN) | 161 (7: IDN, KOR, NGA, LKA, MAR, DZA, MYS) |
| revoltas e guerras coloniais | 0 | 0 |
| concessões por vínculo | — | 17, de NZL/mandato em 1932 a AUS/mandato em 1960 |
| PIB mundial em 2025 (bilhões) | 94 565 | 79 602 (−15,8 %) |

- **A onda sai mais cedo**, ao contrário do que se esperava. Desligada, a primeira resposta
  `SelfRule` põe a lei em todas as colônias do dono, e o limite da I1 freia todas. Ligada, ela
  freia só as do mesmo vínculo, e as outras seguem sem freio. A conta é minha; o efeito da lei
  em cada unidade não foi medido.
- **A metrópole passa a recusar** em 7 unidades, porque a resposta muda de vínculo para vínculo.
  Nenhuma chega à revolta.
- **A queda do PIB vem a partir de 1975:** −3 % em 1975, −9,5 % em 1985 e −15,8 % em 2025.
  Quase toda é dos EUA (série `gdp` por país do `--history-out`, base contra ligada): 86,5 % da
  diferença do mundo em 2025 e toda a de 1975; o resto do mundo cai 2,6 % em 2025. A diferença
  americana abre entre 1963 (−1,2 %) e 1967 (−20 %) e cai de novo de 1990 a 1995. Cai a indústria
  da metrópole (em 1970, eletricidade 1 003 881 contra 644 959 e aço 98 706 contra 75 700),
  enquanto o carvão sobe (172 608 contra 217 668). No log, o juro básico dos EUA é 3,4 % contra
  0,5 % em 1965 e 3,5 % contra 6,3 % em 1975. A I2 não toca os EUA (as Filipinas saem em 2004
  nas duas rodadas).
- **O mecanismo foi medido depois, na calibração** (`confidence.pt-BR.md`, "A faixa morta", #598;
  `rules-together.pt-BR.md`): a queda dos EUA nos anos 1960 é a trava da construção. Falta
  explosivo, nenhuma obra termina, o dinheiro prometido fica preso e o fundo fica em 18 % do PIB.
  Ela some com `construction_loop_fix`, que entra no perfil da RD1. Na primeira tabela da RD1
  (cheio + I1 + `construction_loop_fix` + fronteiras, relatório da calibração), os EUA ficam entre
  −3 % e +1 % em 2025. A hipótese anterior (um desvio que nasce fora dos EUA, chega por comércio
  ou preço e o investimento americano amplia) era conta minha e fica só como registro.
- **Pendente: fragilidade dos EUA com a chave.** No perfil de 65 chaves + I1, o PIB americano cai
  20 % entre 1963 e 1967, sem mudança de território, de lei ou de confiança nos EUA. O mecanismo
  não foi medido. Para refazer a comparação mês a mês a partir dos saves de 1963:
  - saídas: `~/Projects/bf-study-data/i2/` (histbase/histon.json, logs, perfis fbase/fon);
  - branch `study/i2` (`873ebb83`), worktree `~/Projects/bf-wt-war-run`.

## 12. Apoio ao movimento por comunidade (para a guerra colonial; decisões CM1 a CM5 tomadas em 2026-12-01)

**Para que serve.** A guerra colonial precisa saber quem, dentro da colônia, apoia o movimento e
quem fica leal: a decisão GC6 do dono conta as forças locais leais como guarnição, a meio
soldado, e a guerra (`war.pt-BR.md`, "Dependências de outros donos") pede
`support[unidade][comunidade]`. Hoje há um só apoio por unidade (`Unit::movement.support`). A
medida da guerra em 2026-11-19 mostrou que uma regra de religião ou de cultura erra na Argélia
(berberes), na Malásia (chineses) e com os harkis.

**O que já existe e serve.** Cada região guarda o povo por comunidade (cultura × religião) e por
profissão (`demography.communities`, `RegionRows`). O catálogo tem a família da cultura e a da
religião. O cenário de 1925 marca, por país e comunidade, os fatores `Elite`, `Organization`,
`LegalStatus` e `Patron`, com a nota que diz qual é (`communities.ron`): os malaios têm
`LegalStatus` (Malay Reservations Enactment de 1913; o Malay Administrative Service só de malaios);
os franceses das colônias, `Elite` e `LegalStatus` (cidadãos contra súditos do indigénat); os
judeus da Argélia, `LegalStatus` (decreto Crémieux, 1870); os kikuyu, `Organization` (Kikuyu
Central Association, 1924). O fator não diz a direção do estatuto (privilegiado ou súdito): só a
nota.

### Como é na vida real, e se a diferença importa

| Caso | Comunidade | Apoio | O que explica | Fonte |
|---|---|---|---|---|
| Malásia, 1948–60 | chineses, cerca de 38 % | alto: cerca de 90 % dos guerrilheiros | causa: pela Federação de 1948, só 375 mil de 1,95 milhão de chineses seriam cidadãos; organização do partido comunista entre os 500 mil posseiros, com apoio "mostly through coercion" | [Ucko, Stabilisation Unit](https://assets.publishing.service.gov.uk/government/uploads/system/uploads/attachment_data/file/766035/Malaya_case_study.pdf), nota 9; [Malayan Emergency](https://en.wikipedia.org/wiki/Malayan_Emergency) |
| | malaios | baixo: 13.588 malaios contra 604 chineses na polícia de 1950 | estatuto privilegiado; longe do núcleo chinês do movimento | [Hansard, 12 jul. 1950](https://api.parliament.uk/historic-hansard/commons/1950/jul/12/malaya-and-singapore-chinese-police) |
| | chineses depois de 1952 | cai | a lei de 1952 deu cidadania a 1,16 milhão de chineses, mais da metade; a MCA (1949) organiza o lado leal | Ucko, mesmo texto |
| Argélia, 1954–62 | colonos, 10,4 % em 1959 | quase nenhum | cidadãos | [Pied-noir](https://en.wikipedia.org/wiki/Pied-noir) |
| | judeus, cerca de 130 mil | baixo; mais de 80 % foram para a França | cidadãos desde 1870 | [Crémieux Decree](https://en.wikipedia.org/wiki/Cr%C3%A9mieux_Decree) |
| | muçulmanos, árabes e berberes | alto, com bolsões leais | causa (súditos); a divisão árabe × berbere não se sustenta: a Cabília quase não deu harkis, o Aurès (também berbere) deu desde 1954; a diferença é de região e organização | [Harki (fr)](https://fr.wikipedia.org/wiki/Harki); [Roberts, LSE](https://www.lse.ac.uk/international-development/Assets/Documents/PDFs/csrc-working-papers-phase-one/wp07-coopting-identity-in-algeria.pdf) |
| | harkis | 63 mil a 78 mil, contra no máximo 50 mil combatentes da FLN em 1961 | organização rival construída pela França (de cerca de 10 mil a mais de 60 mil em um ano com Challe), renda, clã, coerção; a "Algérie française" quase não aparece como motivo | [Harki](https://en.wikipedia.org/wiki/Harki); [Harki (fr)](https://fr.wikipedia.org/wiki/Harki) |
| Quênia, 1952–60 | kikuyu, embu, meru | alto | causa: a terra tomada para as White Highlands | [Mau Mau rebellion](https://en.wikipedia.org/wiki/Mau_Mau_rebellion) |
| | luo, kalenjin | baixo; muitos nos King's African Rifles | longe do núcleo | mesma fonte |
| | guarda kikuyu, mais de 25 mil em 1954 | leal, mas só 10 % se alistaram em Kangema por ódio ao Mau Mau; em Chuka, 40 % tidos como simpatizantes | organização rival: chefes, recrutamento forçado dos suspeitos, recompensas depois (terra, licenças, voto) | [Kikuyu Home Guard](https://en.wikipedia.org/wiki/Kikuyu_Home_Guard); [Branch, ASC Leiden 2005](https://www.ascleiden.nl/pdf/paper2005-02-17.pdf) |
| Indochina, 1946–54 | católicos do norte, 1,14 milhão | baixo: cerca de 60 % foram para o sul em 1954, mais de 70 % em Bui Chu e Phat Diem | organização rival (os bispos tinham milícias); antes de tudo anticomunista | [Operation Passage to Freedom](https://en.wikipedia.org/wiki/Operation_Passage_to_Freedom) |
| | Hòa Hảo e Cao Đài, cada um perto de 1 milhão | baixo: cerca de 20 mil Hòa Hảo armados pela França | organização rival, empurrada pela violência do Viet Minh contra os líderes | [Hòa Hảo](https://en.wikipedia.org/wiki/H%C3%B2a_H%E1%BA%A3o); [First Indochina War](https://en.wikipedia.org/wiki/First_Indochina_War) |

- **A distância que importa não é a da cultura ou da religião da metrópole.** Os Hòa Hảo e os Cao
  Đài estavam tão longe do catolicismo francês quanto os outros vietnamitas e ficaram com a
  França; os berberes eram tão súditos quanto os árabes. O que separa as comunidades é o
  **estatuto legal** (cidadão contra súdito: colonos, judeus da Argélia, malaios) e a
  **proximidade do núcleo organizado do movimento** (malaios e luo longe do núcleo chinês e
  kikuyu). **Importa:** uma regra pela cultura ou religião da metrópole erra os quatro casos.
- **A causa decide qual comunidade se levanta; a organização decide quanto e quem fica leal
  dentro dela.** Os harkis, a guarda kikuyu, a MCA, as milícias católicas e as seitas são
  organização rival. A guarda kikuyu mostra que a lealdade dentro da base era mais recrutamento,
  coerção e recompensa do que convicção. **Importa:** a lealdade dentro da comunidade de base
  vem de uma organização que a metrópole constrói, e que custa, não de um coeficiente fixo.
- **Dar o estatuto mexe no apoio.** A cidadania de 1952 para mais da metade dos chineses da
  Malásia é concessão com efeito medido no apoio. **Importa:** o estatuto é estado que muda, não
  só o dado de 1925.

### Estado

Só com a chave `community_support` ligada (e a `independence`); desligada, nada é guardado e o hash
é o da `main`.

- Em cada `Unit`, uma lista `communities: Vec<CommunitySupport>`, uma linha por comunidade com
  povo na unidade (as linhas de `RegionRows` das regiões da unidade; "outras minorias" numa linha
  só):
  - `id`: a comunidade;
  - `citizen`: se tem estatuto de cidadão ou privilegiado na colônia (do dado de 1925, decisão
    CM3; muda por concessão);
  - `support`: por mil do povo da comunidade na unidade que apoia o movimento;
  - `organization`: por mil, a organização do movimento nela;
  - `rival`: por mil, a organização leal à metrópole nela (decisão CM4).
- `Unit::movement.support` continua existindo e passa a ser a soma ponderada pelo povo,
  `Σ povo_k × apoio_k ÷ povo`. Todo leitor de hoje (mobilização, exigência, revolta, conta da
  metrópole, guerra colonial) continua lendo o apoio da unidade.
- Versão do mundo: o menor número livre no dia do trem.

### Regra (todo 2 de janeiro, no lugar do avanço de hoje quando ligada)

Para cada comunidade `k` da unidade:

1. **Causa medida na comunidade.** As condições do movimento `independence` (`movements.ron`:
   alfabetização, governo próprio, discriminação), com o valor da comunidade:
   - **alfabetização:** a das regiões da unidade, pesada pelo povo da comunidade em cada uma (a
     alfabetização é por região, não por comunidade: é o limite do dado);
   - **discriminação:** a colonial do dono, mais a lei dirigida à comunidade quando há
     (`PoliticsState::targets`); **zero** para a comunidade cidadã (CM3): sem causa, não apoia;
   - **governo próprio:** o colonial do dono, igual para todos.
   A pressão `p_k` é a menor margem entre as condições, como hoje.
2. **Alcance da organização do movimento** `a_k` (CM1 e CM2): a organização da própria
   comunidade, mais a das outras da unidade pesada pelo povo e pela proximidade entre as duas
   (mesma cultura e religião: 1000; mesma família de cultura ou mesma religião: `near`; o resto:
   `far`), entre um piso `reach_floor` e 1000. O núcleo é endógeno: é a comunidade em que o apoio
   e a organização cresceram primeiro, pela causa.
3. **Freio da organização rival** `r_k` (CM4): `1000 − rival_k`.
4. **Apoio.** Sobe `growth × p_k × a_k × r_k` por ano (o `growth` do movimento); sem causa, cai pela
   meia-vida do movimento, como hoje. Teto 1000.
5. **Organização do movimento.** Fecha `org_follow` por mil por ano da distância até o apoio da
   comunidade. Semeada em 1925 com `org_seed` onde `communities.ron` marca `Organization` para a
   comunidade nas colônias do dono (CM2, revista pela medida): a Kikuyu Central Association; os
   chineses da Malásia (pelos ramos do KMT, rival do partido comunista: o lado certo pela
   organização errada).
6. **Organização rival.** Sobe `rival_on_status` quando a comunidade recebe o estatuto de cidadão
   (CM3) e, quando a guerra ligar a leitura, com o recrutamento de forças locais nela (GC6,
   `CommunityState::raise_rival`); cai pela meia-vida do movimento. Sem concessão e sem guerra,
   fica em zero.
7. **O estatuto concedido (CM3).** O jogador concede por `GameCommand::GrantStatus { unit,
   community }`, que age no 2 de janeiro seguinte. A metrópole sem jogador que recusa uma
   exigência concede à comunidade com mais apoiadores quando ela é minoria da unidade (abaixo de
   `grant_max_share`): a cidadania de 1952 a mais da metade dos chineses da Malásia. A comunidade
   cidadã perde a causa e fica cidadã.

**Neutro, e de volta ao apoio de hoje.** Com uma comunidade só, sem cidadãos, alcance 1000 e rival
zero, a regra é a de hoje, linha por linha (teste). Com várias comunidades de causa igual, alcance
1000 e rival zero, a soma ponderada dá o apoio de hoje, a menos do arredondamento por linha (teste:
diferença por unidade de no máximo 1 por mil).

### Quem lê

- **A unidade:** apoio e mobilização pela soma; nada muda para a exigência, a revolta e a conta da
  metrópole.
- **A guerra colonial** (CM5), cada leitura atrás da chave da própria guerra:
  - forças locais (GC6): o povo leal `Σ povo_k × (1 − apoio_k)`, com o teto de 40 por mil da
    guerra; recrutar nelas sobe a organização rival da comunidade;
  - irregulares: o recrutamento sai de `Σ povo_k × apoio_k`, por comunidade;
  - reassentamento (GC7): corta o recrutamento por comunidade.
  A guerra lê `independence::community_support(world, unidade)`.
- **A tela:** a janela da colônia mostra, por comunidade, o apoio, a organização dos dois lados e a
  condição mais fraca.

### Conferência com os quatro casos (o que a regra deve dar, sem forçar número)

- **Malásia:** com os malaios marcados como privilegiados (CM3), a causa fica nos chineses e nos
  indianos; a organização cresce primeiro nos chineses e chega pouco aos malaios (`far`). Cidadania
  dada aos chineses (concessão) derruba o apoio deles. *Regra quebrada:* malaios com apoio acima
  dos chineses.
- **Argélia:** colonos e judeus cidadãos sem apoio; árabes e berberes com a mesma causa e
  proximidade `near` (mesma religião), apoio alto nos dois; os harkis saem da organização rival
  que a França recruta na guerra. *Regra quebrada:* berberes muito abaixo dos árabes sem causa
  diferente; colonos com apoio.
- **Quênia:** o núcleo nasce na maior comunidade com causa (os kikuyu, 32,8 % do estado KEN em 1925); luo
  (`far`) quase sem apoio; kamba e luhya (família bantu, `near`) entre os dois. A guarda kikuyu é a
  organização rival da guerra. *Limite do dado:* a terra das White Highlands não é causa medida;
  embu e meru estão dentro dos kikuyu no cenário.
- **Indochina:** os vietnamitas católicos (5 % do estado VNM em 1925) ficam `near` do núcleo budista
  vietnamita; a lealdade deles vem da organização rival (a Igreja), que precisa de semente
  (decisão CM4). *Limite do dado:* Hòa Hảo e Cao Đài não são comunidades no cenário (o povo está
  em `vietnamese/mahayana`); a regra não os separa.

### Medido (101 anos, `independence` e `community_support` ligadas, head `ef2962d4`)

Rodada em `target/cms/on101.log`: determinismo entre threads OK, save de 1975 recarregado com o
mesmo hash (`462c1ff5…`). Três independências (uma nos anos 1950, duas nos 1980). Apoio por
comunidade no fim (2026), por mil, com a organização do movimento entre parênteses:

| Unidade | Resultado | Leitura |
|---|---|---|
| Quênia | kikuyu 42 (62); luhya e kamba 27 (42); luo 16 (34); ingleses 0 | passa: o núcleo kikuyu, os bantos vizinhos no meio, os luo longe |
| Malásia | chineses 50 (69); tâmeis 20 (37); malaios 0 (cidadãos) | passa |
| Argélia | árabes e berberes 0 no fim (a causa acabou), com organização igual, 18 e 17; franceses e judeus 0 (cidadãos); espanhóis com organização 20 | passa; os espanhóis são a dependência anotada (as leis de 1889 e 1893 sem fonte lida) |
| Indochina | todos 0 no fim (a causa acabou); budistas e católicos com a mesma organização, 13 e 14 | os católicos não se separam: falta a semente da organização leal (CM4), comunidade por comunidade com fonte |

**O que a medida mudou na regra.** A primeira medida (head `9e21754a`) deu o mesmo apoio a todas as
comunidades não cidadãs. Três causas, corrigidas no head `ef2962d4`:
- o piso de 1 por mil por ano da regra de hoje dava o mesmo ritmo a todas quando a causa é fraca;
  abaixo do ritmo cheio, o crescimento agora acumula frações de ano a ano (no ritmo cheio, o caso
  neutro, nada muda);
- a organização seguia o apoio no mesmo ritmo em todas; agora segue no ritmo do alcance, e quem
  está longe do núcleo se organiza devagar;
- a religião `folk` contava como a mesma religião e ligava os luo aos kikuyu; as religiões
  tradicionais locais não ligam ninguém.

**A onda cai.** Sem o piso, as comunidades longe do núcleo crescem mais devagar e o apoio da
unidade fica menor: 3 independências em 101 anos, contra 6 com a primeira versão. A chave fica
desligada; o ritmo é da rodada de calibração.

**Custo medido** (CPU de 10 anos, 1 thread, o mesmo slot): o sistema `independence` passa de 43,8
para 53,7 ms. O tempo de usuário, 22,60 s sem a chave e 24,08 s com ela, mede dois mundos
diferentes (a regra ligada muda o caminho das colônias), não o custo do sistema.

### Custo

83 unidades em 1925, até 9 linhas por unidade, uma vez por ano: menos que o povo por região que
a demografia já soma todo mês. Estado: 8 bytes por linha, cerca de 6 KB no save. Medir na
bateria (CPU de 10 anos contra a `main`).

### Decisões do dono (decididas em 2026-12-01: CM1 a CM4 na recomendada; CM5 pelo orquestrador)

| Código | Pergunta | Decidido | Alternativa recusada |
|---|---|---|---|
| CM1 | Que distância separa as comunidades | a proximidade ao núcleo organizado do movimento (cultura e religião entre as comunidades), mais o estatuto legal na causa | a distância da cultura e da religião da metrópole; erra os Hòa Hảo, os Cao Đài e os berberes |
| CM2 | A organização do movimento | **revista pela medida:** um estoque por comunidade semeado pelo fator `Organization` das colônias do dono em 1925, que cresce com o apoio e alcança as comunidades próximas | sem semente, o núcleo nascendo só da causa; medido, não separa os kikuyu dos luo |
| CM3 | O estatuto legal | marcar no dado de 1925 quem é cidadão ou privilegiado na colônia (colonos, judeus da Argélia, malaios), sem causa para eles; a concessão do estatuto é um passo novo da resposta da metrópole | a mesma discriminação para todos os nativos; malaios e judeus apoiariam como os outros |
| CM4 | A lealdade dentro da comunidade de base | uma organização rival por comunidade, que a metrópole constrói ao recrutar forças locais e ao conceder o estatuto; semente em 1925 só onde o dado marca organização própria leal (a Igreja vietnamita, a decidir comunidade por comunidade com fonte) | sem organização rival: leal é só `1 − apoio`; os harkis e a guarda kikuyu viram resíduo, sem custo nem escolha |
| CM5 | Quem lê | **decidida pelo orquestrador (engenharia), na recomendada:** a unidade pela soma (neutro); a guerra colonial nas forças locais, nos irregulares e no reassentamento, atrás da chave dela | só a guerra lê |
