# Quem decide cada alavanca: governo, pasta ou lei

Estado: desenho, **sem código**. Segue as decisões AV1 a AV5 do dono, de 2026-12-23. As referências
de código foram lidas no `main` `12090a32`; nada foi medido ainda. Chave proposta:
`folder_delegation`, desligada.

## O problema

Hoje cada alavanca do governo tem dois modos: "Regra histórica" e "Fixado". O primeiro não é uma
decisão que um governo tome, porque um fato histórico é resultado de causas. Também não é "deixar o
governo governar": a IA reage à ameaça no orçamento militar, no serviço, na pesquisa e na tarifa, e o
país do jogador fica fora dessas regras. Quem deixa tudo na regra fica parado na defesa enquanto os
outros se armam.

## A regra

Cada alavanca do país do jogador está em um destes estados:

| Estado | Quem move | O que a tela oferece |
|---|---|---|
| **Você decide** | o jogador; o valor fica até ele mudar | o controle e "Devolver à pasta" |
| **A pasta decide** | a pasta, pela diretriz, com a conta que a IA usa nos outros países | o valor de agora, o motivo e "Assumir" |
| **Não é do governo** | quem a lei manda | o valor, quem decide e o link para a lei |

1. **Delega-se por pasta.** São seis: Fazenda, Moeda, Comércio, Defesa, Obras e Pesquisa. O jogador
   pode assumir uma alavanca só; o resto da pasta continua delegado.
2. **Assumir começa do valor de agora.** Nada salta no dia em que o jogador assume.
3. **Assumir a pasta** é assumir todas as alavancas dela. **Delegar a pasta** devolve todas.
4. **A partida começa com tudo delegado**, com a diretriz "manter o rumo", a única da primeira
   versão: a pasta faz o que o governo da IA faria no mesmo país.
5. **A lei vem antes.** Uma alavanca que a lei tira do governo não obedece nem ao jogador nem à
   pasta. O valor que o jogador tinha escolhido fica guardado e volta a valer se a lei mudar.
6. **"Histórico" sai das alavancas.** Fica como regra de campanha para os outros países e como régua
   nos gráficos. No país do jogador, nenhuma regra age por data.

## As alavancas, por pasta

"Conta de hoje" é a regra que roda com a alavanca em `None`, a mesma para todos os países. "Conta da
IA" é o que ela faz além disso e o país do jogador não recebe.

| Pasta | Alavanca (comando) | O que a pasta delegada usa |
|---|---|---|
| Fazenda | Imposto de renda (`SetTaxRates`) | conta de hoje, sem data (ver "Dependências"), e a sobretaxa do rearmamento (`war/rearm.rs`, `january`) |
| | Servidores e clero, salário público (`SetPayroll`, `SetPublicPay`) | conta de hoje |
| | Reserva e excedente (`SetTreasury`) | conta de hoje |
| | Teto de déficit, compras do Estado (`SetDeficitCap`, `SetStatePurchases.goods`) | conta da IA, `ai_budget` |
| | Propaganda (`SetPropaganda`) | conta de hoje |
| Moeda | A quem o banco central responde (`SetCentralBank`) | conta de hoje, sem data |
| | Juros (`SetPolicyRate`) | conta de hoje (regra de Taylor e cobertura do ouro) |
| | Onde colocar os títulos (`SetIssuance`) | conta de hoje |
| | Defesa do câmbio no ouro e controle de capital (`SetGoldPosture`, `SetCapitalControls`) | conta de hoje e `ai_currency` |
| Comércio | Tarifa por bem (`SetGoodsTariff`) | conta de hoje (lei de comércio) |
| | Pontos por parceiro (`SetPartnerTariff`) | conta da IA, `ai_economic_pressure` |
| Defesa | Parte militar das compras (`SetStatePurchases.military`) | conta da IA, `ai_budget` |
| | Meses de serviço (`SetServiceMonths`) | conta da IA, `ai_mobilise` |
| | Encomenda de navios e aviões | conta da IA, `war/ai_orders.rs`; substitui o botão de `SetThreatOrders` |
| | Composição, escola de estado-maior (`SetComposition`, `SetOfficerSchool`) | conta de hoje |
| | Requisição, expedição, economia de guerra (`SetRequisition`, `SetExpedition`, `SetWarEconomy`) | conta de hoje |
| Obras | Prioridades e ordem da fila (`SetPublicPriority`, `SetWorksOrder`) | conta de hoje; o jogador pode pedir uma obra sem assumir a pasta |
| Pesquisa | Foco (`SetResearch`) | conta de hoje e o foco militar do `ai_mobilise` |

**Método por prédio** (`SetMethod`) não entra em pasta. Quem decide são os donos; o governo pode
fixar se a lei de propriedade deixa. A tela mostra "Os donos decidem" no lugar de "Regra histórica".

**Fora da delegação**, sempre do jogador: guerra, crise, tratados, frentes, uso de arma nuclear,
troca de país e libertação de território.

### Atos raros: a pasta propõe, o jogador assina

A IA também muda a lei de conscrição, impõe embargo, desvaloriza ou deixa o ouro por escolha e abre programa nuclear. São atos
raros, que custam a desfazer. A proposta é que a pasta delegada **não** os faça: ela põe a proposta
nas Agendas, com o motivo, e o jogador assina ou recusa. As alavancas reversíveis ela move sozinha.
Isto depende da decisão DL1, abaixo.

## O que não é do governo, por lei (primeira versão)

| Alavanca | Quando | O que falta |
|---|---|---|
| Juros | o banco central é autônomo | hoje a taxa do jogador vale mesmo com o banco autônomo (`econ/money.rs`, `rate_command`) |
| Emissão de moeda para o Tesouro | o banco central é autônomo | já é assim: o banco autônomo não empresta ao Tesouro (`Money::subordinate`); falta a tela dizer |
| Método | a lei de propriedade é `laissez_faire` | já recusado (`econ::industry::may_fix`); falta a tela no formato novo |
| Imposto acima do teto | a lei de tributação corta a classe | já cortado (`cap_taxes`). A alavanca continua do governo; a lei é o limite dela, e a tela mostra o teto |

`SetIssuance` não é emissão de moeda: ela escolhe se os títulos do Tesouro saem em casa, fora em
moeda própria ou fora em dólar. Por isso continua com o governo mesmo com o banco autônomo (DL2).

## Estado e save

Um campo novo no fim do `GameWorld`:

```rust
pub struct Delegation {
    /// O país do jogador; vazio até a primeira semana com a chave ligada.
    pub country: Option<u16>,
    /// Uma diretriz por pasta.
    pub directives: [Directive; 6],
    /// As alavancas que o jogador assumiu, em ordem.
    pub taken: Vec<LeverId>,
    /// As últimas mudanças feitas pelas pastas, no máximo 48.
    pub log: Vec<FolderMove>,
}
```

- **Por que guardar quem assumiu.** O valor sozinho não diz: `ai_budget` grava `Some` nos mesmos
  campos de `Levers` que o comando do jogador.
- **A pasta não tem estado próprio.** "Sua" é a pasta com todas as alavancas assumidas; "delegada",
  a que não tem nenhuma. Não há como os dois registros discordarem.
- **Versão:** 100, reservada para a fatia 1, com a TR1 na 99. Se a fatia 1 ficar pronta antes da TR1,
  o orquestrador decide quem leva qual; o número não se grava antes disso. A migração deixa o
  campo vazio, e vazio ele fica fora do hash.
- **Campanha antiga.** Na primeira semana com a chave ligada, o que o jogador tinha fixado entra em
  `taken`, e o resto fica delegado. Com a chave desligada, a campanha continua igual.
- **Campanha antiga em que o jogador já trocou de país.** O país de agora pode trazer valores que a
  IA fixou antes da troca, e o save não diz quem os pôs. Eles também entram em `taken`: é mais seguro
  que soltar um valor que o jogador pode ter querido. A faixa da pasta avisa uma vez, com os valores
  e "Devolver à pasta".
- **Troca de país com a chave ligada.** O país novo começa todo delegado, e os valores que a IA tinha posto nele não
  contam como do jogador. O país deixado volta inteiro à IA, sem diretriz.

## Comandos

Dois, no fim do `GameCommand`:

- `SetFolder { tag, folder, rule }`: `rule` é `Delegated(Directive)` ou `Own`. `Own` fixa todas as
  alavancas da pasta no valor de agora, num comando só.
- `ReturnLever { tag, lever }`: devolve uma alavanca à pasta. Serve também às que hoje não têm como
  voltar: controle de capital, prioridades das obras e meses de serviço.

Os comandos de hoje continuam e, com a chave ligada, também marcam a alavanca como assumida. `None`
passa a valer o mesmo que `ReturnLever`. Assim, os saves com histórico de comandos continuam lendo.

## Onde a pasta chama a conta da IA

Uma função só responde quem move a alavanca:

```rust
/// Se a conta da IA move `lever` do país `ci`: todo país sem jogador, e o do jogador com a chave
/// ligada, a alavanca não assumida e nenhuma lei que a tire do governo.
pub fn ai_moves(world: &GameWorld, ci: usize, lever: LeverId) -> bool
```

Ela entra no lugar do teste "é o país do jogador?" nestes pontos. Com a chave desligada, devolve o
mesmo que o teste de hoje.

| Onde | Hoje | Passa a |
|---|---|---|
| `war/budget.rs`, `plans_from` e `plans_at_war` | pula o jogador | planejar para ele; gravar só os campos não assumidos |
| `war/budget.rs`, janeiro da sobretaxa | pula o jogador | valer se o imposto está delegado |
| `war/mobilise.rs`, `steps` | pula o jogador | meses e foco por `ai_moves`; a lei, conforme a DL1 |
| `war/system.rs`, encomendas de janeiro | jogador só com `SetThreatOrders` | `ai_moves` |
| `pressure.rs`, `moves` | pula o jogador | tarifa por `ai_moves`; embargo, conforme a DL1 |
| `econ/gold.rs`, `step` (`governed`) | pula o jogador | postura por `ai_moves`; saída por escolha, conforme a DL1 |

**Uma alavanca assumida dentro de um plano.** `ai_budget` calcula juntos a parte militar, as compras
e o teto de déficit. Se o jogador assumiu um dos três, o plano precisa tratá-lo como dado e ver até
onde os outros dois chegam. Só deixar de gravar o campo faria o plano prometer um orçamento que não
acontece, e o motivo na tela sairia errado.

As outras regras que hoje pulam o jogador (crises, alianças, entrada em guerra, uso nuclear, a troca
de armas velhas, a guarnição de ocupação) não são alavancas e ficam como estão.

## Como o motivo chega à tela

- **O que a pasta fez:** cada mudança grava um `FolderMove { date, lever, from, to, motive }`. O
  motivo é um código com seus números, nunca texto. Os do orçamento militar já existem como
  `war::budget::Bound`: a ameaça, o teto de paz, o apoio à guerra, a falta de forças.
- **Por que o valor é este:** para as contas de hoje, a tela lê os termos da própria conta (nos juros:
  inflação, folga da economia, cobertura do ouro). Nada disso vai ao save.
- **Exemplo:** "Defesa subiu a parte militar de 22 % para 26 %: a ameaça chega a 640 por mil da nossa
  força."
- Só mudança que o jogador perceberia vai para o registro: um passo menor que o arredondamento da
  tela atualiza a última linha.

## Tela

- Cada aba do Governo abre com a faixa da pasta: quem decide, a diretriz, quantas alavancas são suas
  e a última mudança com o motivo. Pesquisa ganha a mesma faixa na janela dela.
- Cada alavanca mostra um selo ("Sua", "Fazenda", "Banco central", "Os donos") no lugar do seletor de
  dois modos. Mexer no controle de uma alavanca delegada pede "Assumir" antes.
- Um painel por ação: as pastas se delegam nas abas delas. A Visão geral lista as seis, com link.
- Os gráficos podem mostrar a série histórica como régua, identificada como tal.
- A tela nova só aparece com a chave ligada. Até lá a de hoje fica como está.

## Dependências

| De quem | O quê |
|---|---|
| Calibração | trocar por causa as duas regras por data: `historical_rates` (`econ/public.rs`), que `war/rearm.rs` também lê, e `AUTONOMY_YEAR` (`econ/money.rs`) |
| Guerra | `plans_from` com alavanca dada como fixa; `steps` do `ai_mobilise` separando meses, foco e lei; as encomendas de janeiro |
| Interface | o estado, os comandos, `ai_moves`, `pressure.rs`, `gold.rs`, o registro e as telas |

## Fatias

1. **Estado e comandos**, sem ninguém ler: save, migração, `player_commands`.
2. **Moeda e "por lei"**: juros com banco autônomo.
3. **Defesa e Fazenda**, com a parte da guerra.
4. **Comércio, Obras e Pesquisa**.
5. **Telas**: a faixa da pasta, o selo e o motivo. Só depois delas a chave liga no `rd1`.

As fatias 1 e 2 não esperam a calibração. A 3 espera o desenho dela para a base do imposto (DT1): a
sobretaxa de janeiro do `war/rearm.rs` lê `historical_rates`. O que depende da DL1 só entra em código
depois da resposta do dono; a fatia 1 não depende.

## Testes

O bench roda sem jogador. Por isso, ligar a chave no `rd1` não mexe em nenhuma referência, e hash
igual ali não prova que a delegação funciona. As medidas que contam são o teste "jogador com tudo
delegado anda como o mesmo país sem jogador" e o dono jogando.

- Chave desligada: hashes de 10 e de 101 anos do padrão e do `rd1` iguais aos do `main`.
- Chave ligada e sem jogador: hash igual ao da chave desligada, porque nada muda para a IA. A fatia
  2 é a exceção só se algum país sem jogador tiver taxa fixada, o que nenhuma regra faz hoje.
- Chave ligada, jogador com tudo delegado: as alavancas do país andam como as do mesmo país sem
  jogador, no mesmo mundo.
- Assumir e devolver uma alavanca no mesmo dia não muda o mundo na semana seguinte.
- Uma alavanca assumida não se move, com as vizinhas da pasta se movendo.
- Campanha antiga com valores fixados: abre com o mesmo hash e, ligada a chave, os mantém.
- Campanha antiga em que o jogador trocou de país antes de a chave ligar: os valores fixados pela IA
  ficam como assumidos, o aviso aparece uma vez e "Devolver à pasta" os solta.
- Sair de um país e entrar em outro não deixa alavanca assumida em nenhum dos dois.

## Decisões em aberto

| Código | Pergunta | Recomendada | Alternativa |
|---|---|---|---|
| DL1 | A pasta delegada faz sozinha os atos raros (lei de conscrição, embargo, deixar o ouro por escolha, programa nuclear)? | Não: propõe nas Agendas e o jogador assina | Sim, como os governos da IA |
| DL2 | A colocação dos títulos (`SetIssuance`) sai do governo quando o banco central é autônomo? | Não: a dívida é do Tesouro; o banco autônomo só deixa de emitir para ele | Sim: a alavanca trava junto com os juros |
