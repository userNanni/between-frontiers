# Quem decide cada alavanca: governo, pasta ou lei

Estado: as seis pastas estão no código (`delegation.rs`), com a chave `folder_delegation` desligada.
O imposto de renda ainda não entrou na da Fazenda: segue o calendário até a regra por causa da DT1. Segue as decisões AV1 a AV5, DL1, DL2 e DT1 do dono, que valem
desde 2026-12-23, 22h20, todas na opção recomendada. O dono pôs uma condição: depois de jogar, tudo
isto será revisto pelo prazer de jogar (ver "Revisão de diversão"). As referências de código foram
lidas no `main` `12090a32`, e as da pasta Moeda conferidas no `0e70646e`; nada foi medido ainda.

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
| Fazenda | Imposto de renda (`SetTaxRates`) | **pendente:** conta de hoje, sem data (ver "Dependências"); a sobretaxa do rearmamento (`war/rearm.rs`, `january`) entra junto com ele (RF1) |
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
raros, que custam a desfazer. A pasta delegada **não** os faz sozinha (DL1): ela põe a proposta nas
Agendas, com o motivo, e o jogador assina ou recusa. As alavancas reversíveis ela move sozinha.

### Pesquisa e Obras

- **Foco da pesquisa.** Em janeiro a pasta escolhe a técnica militar que a IA escolheria
  (`war::mobilise`). Com `military_focus_in_time` ligada e nenhuma técnica militar do seu tempo, ela
  solta o foco e diz por quê. Escolher uma técnica assume o foco; devolver o foco o limpa.
- **Foco concluído.** O foco continua com quem o escolheu, e a pesquisa segue para a ciência mais
  barata. A tela avisa; nada volta à pasta sem um ato do jogador.
- **Pesos e ordem das obras.** A pasta usa os pesos da regra e a ordem de chegada. Mudar um peso, ou
  marcar "só a minha lista", assume os pesos; mover uma obra assume a ordem. Pedir uma obra não
  assume nada.
- **Save anterior ao 108 com as pastas abertas.** O teto de déficit e as compras do Estado que já
  estavam fixados são do jogador, porque até ali nenhuma pasta os movia.
- **Save anterior ao 106 com as pastas abertas.** O foco e os pesos que já estavam mudados são do
  jogador.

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

Um campo no fim do `GameWorld` (save 101; as variantes da Defesa, saves 104 e 105; as da
Pesquisa e das Obras, save 106; as da Fazenda, save 108), `delegation::Delegation`:

```rust
pub struct Delegation {
    /// O país do jogador; vazio até as pastas olharem para ele pela primeira vez.
    pub country: Option<u16>,
    /// As alavancas assumidas que o próprio valor não denuncia (os pontos por parceiro, a parte
    /// militar das compras e as encomendas de janeiro).
    pub taken: Vec<Lever>,
    /// As últimas mudanças feitas pelas pastas, no máximo 48, com o motivo.
    pub log: Vec<FolderMove>,
    /// Os atos raros propostos, com o motivo; o recusado fica até o motivo passar.
    pub offers: Vec<Offer>,
    /// Os alvos dos embargos assinados a partir de uma proposta.
    pub signed: Vec<u16>,
}
```

- **Por que guardar quem assumiu.** Nos pontos por parceiro a pasta grava no mesmo lugar que o
  comando do jogador, e o valor sozinho não diz de quem é. Na Defesa vale o mesmo para a parte
  militar, que o `ai_budget` grava, e para as encomendas, que entram na mesma fila das do jogador.
- **Diretriz.** Só existe uma, "manter o rumo", e por isso ela não é gravada ainda.
- **A pasta não tem estado próprio.** "Sua" é a pasta com todas as alavancas assumidas; "delegada",
  a que não tem nenhuma. Não há como os dois registros discordarem.
- **Versão.** A migração deixa o campo vazio, e vazio ele fica fora do hash. Sem jogador ele nunca
  se enche: ligar a chave não muda uma rodada do bench.
- **Moeda e tarifa por bem não precisam de `taken`.** Nenhuma regra da IA grava esses valores;
  só o comando do jogador grava. Ali, valor fixado quer dizer alavanca assumida.
- **Campanha antiga.** Na primeira ordem ou na primeira semana com a chave ligada, o que o jogador tinha fixado entra em
  `taken`, e o resto fica delegado. Com a chave desligada, a campanha continua igual.
- **Campanha antiga em que o jogador já trocou de país.** O país de agora pode trazer valores que a
  IA fixou antes da troca, e o save não diz quem os pôs. Eles também entram em `taken`: é mais seguro
  que soltar um valor que o jogador pode ter querido. A faixa da pasta avisa uma vez, com os valores
  e "Devolver à pasta".
- **Troca de país com a chave ligada.** O país novo começa todo delegado, e os valores que a IA tinha posto nele não
  contam como do jogador. O país deixado volta inteiro à IA, sem diretriz.

## Comandos

Três, no fim do `GameCommand`:

- `ReturnLever { tag, lever }`: devolve uma alavanca à pasta. Serve também às que hoje não têm como
  voltar: controle de capital, prioridades das obras e meses de serviço.
- `TakeLever { tag, lever }`: assume no valor de agora uma alavanca que o valor não denuncia. As
  outras são assumidas pelo comando delas. A pasta inteira se assume ou devolve com um comando por
  alavanca, sem um `SetFolder`.
- `RefuseOffer { tag, act }`: recusa um ato proposto. Assinar é o comando do próprio ato: `Embargo`,
  `SetGoldStandard` com `GoldChoice::Devalue`, que move a paridade uma vez e não escolhe regime, ou
  `NuclearProgramme` com a parcela proposta.

Há ainda um da sessão, `OpenFolders`: com a chave ligada, ela o grava antes da primeira ordem da
campanha. As pastas olham para o país às terças; sem ele, a alavanca mexida em pausa no primeiro dia
não ficava marcada como do jogador, e a pasta a mudava em janeiro. Os meses de serviço são a exceção:
a reserva por classe nasce na primeira segunda-feira da campanha, e antes dela não há meses a fixar
nem tela que os ofereça.

E outro da sessão, `OpenFoldersDelegated`: quando alguém assume um país numa campanha que corria sem
jogador, a sessão o grava logo depois de `ChoosePlayer` ou `SwitchCountry`, e as pastas abrem com tudo
delegado. Sem ele, o que a IA tinha deixado nas alavancas que o valor não denuncia (parcela militar,
tarifa por parceiro, foco da pesquisa, pesos das obras) contava como escolha do jogador. Com as pastas
já abertas ou a chave desligada, a sessão o recusa. Um save antigo que já tinha jogador continua a
abrir por `OpenFolders`: ali o que está fixado é do jogador.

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
| `war/budget.rs`, `plans` e `plans_at_war` | pula o jogador | feito: um plano só, que move a parte militar (Defesa), o teto de déficit e as compras (Fazenda); a alavanca assumida entra como dado |
| `war/budget.rs`, janeiro da sobretaxa, e `rearm::pay`, o fundo de rearmamento em paz | pula o jogador | continua a pular; passa a valer quando o imposto de renda entrar na pasta (RF1) |
| `war/mobilise.rs`, `steps` | pula o jogador | feito: meses por `ai_moves`, e a lei vira proposta em janeiro; o foco segue do jogador até a pasta da Pesquisa |
| `war/system.rs`, encomendas de janeiro | jogador só com `SetThreatOrders` | feito: `ai_moves` |
| `war/nuclear_ai.rs`, `steps` | pula o jogador | feito: o programa vira proposta em janeiro; teste e fim do programa seguem do jogador |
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
- Um painel por ação: as pastas se delegam nas abas delas. A lista geral fica na aba
  Orçamento, que já é a da Fazenda: diz quem decide em cada uma das outras e abre a página dela.
- Os gráficos podem mostrar a série histórica como régua, identificada como tal.
- A tela nova só aparece com a chave ligada. Até lá a de hoje fica como está.

## Dependências

| De quem | O quê |
|---|---|
| Calibração | trocar por causa as duas regras por data: `historical_rates` (`econ/public.rs`), que `war/rearm.rs` também lê, e `AUTONOMY_YEAR` (`econ/money.rs`) |
| Guerra | `plans_from` com alavanca dada como fixa; `steps` do `ai_mobilise` separando meses, foco e lei; as encomendas de janeiro |
| Interface | o estado, os comandos, `ai_moves`, `pressure.rs`, `gold.rs`, o registro e as telas |

## Fatias

Cada fatia entrega uma pasta que se joga de ponta a ponta, com a tela. Pasta que ainda não chegou
mantém a tela de hoje.

| Fatia | O que muda para o jogador | `bf-sim` | Save |
|---|---|---|---|
| 1. **Moeda** | A aba abre com a faixa da pasta. Cada alavanca mostra quem decide, o valor, o motivo e "Assumir" ou "Devolver à pasta". Com o banco central autônomo, os juros saem da mão do governo | sim | não |
| 2. **Comércio** e propostas | A pasta sobe e desce a tarifa contra um rival e diz por quê. Embargo e desvalorização chegam como proposta nas Agendas | sim | sim: o campo `Delegation` |
| 3. **Defesa** | O orçamento militar, os meses de serviço e as encomendas passam a reagir à ameaça. Lei de conscrição e programa nuclear são propostas | sim, com o thread da guerra | não, se o campo da fatia 2 servir |
| 4. **Fazenda** | Em guerra, o teto de déficit abre e as compras crescem. Folha, salário público, reserva e propaganda ganham dono. O imposto fica para depois da DT1 | sim, depois da fatia 3 | sim: variantes no enum da alavanca |
| 5. **Obras e Pesquisa** | A mesma faixa e os mesmos selos; o foco militar da pesquisa vem da Defesa. A aba Orçamento lista as pastas e "Regra histórica" some da última alavanca | pouco | não |

**A fatia 1 em detalhe:**

- **Regra:** com a chave ligada e o banco autônomo, `econ/money.rs` ignora `rate_command`. O valor
  fica guardado e volta a valer se o banco voltar a responder ao Tesouro.
- **Comando:** `ReturnLever`, no fim do `GameCommand`. O controle de capital hoje não tem como voltar
  à regra. "Assumir" usa os comandos que já existem, com o valor de agora.
- **Tela:** juros, a quem o banco responde, colocação dos títulos, defesa do câmbio e controle de
  capital. A escolha do banco passa de três opções para duas (responde ao Tesouro, autônomo), mais
  "Devolver à pasta". A colocação dos títulos continua do governo com o banco autônomo (DL2).
- **O que fica como está:** até a DT1 entrar, a pasta que decide sobre o banco ainda segue a regra
  com data (`AUTONOMY_YEAR`), e a tela diz isso. Até a fatia 2, a pasta segura a paridade como hoje e
  não propõe desvalorizar.

**A fatia 2 em detalhe:**

- **Regra:** com `folder_delegation` e `ai_economic_pressure`, a conta trimestral da IA
  (`pressure::moves_of`) vale também para o país do jogador. Os pontos por parceiro andam um degrau
  por trimestre, enquanto a alavanca estiver com a pasta, e cada mudança fica gravada com o motivo.
- **Embargo:** o que a IA faria vira proposta. A pasta só propõe levantar um embargo que nasceu de
  proposta dela; o que o jogador impôs sozinho é ele que levanta.
- **Desvalorizar:** com `ai_currency`, a pasta da Moeda propõe quando a IA desvalorizaria: no ouro,
  com a cobertura curta há semanas, o desemprego em alta no ano e nenhuma desvalorização desde a
  última adesão.
- **Tela:** faixa, selos e motivos na aba Comércio, com as cinco últimas mudanças. As propostas ficam
  nas Agendas, acima das Decisões, e no Acompanhamento.
- **Limite conhecido:** quem observa o mundo e só depois escolhe um país encontra os pontos que a IA
  pôs nele contados como seus, como na campanha antiga; "Devolver à pasta" resolve.

**A fatia 3 em detalhe:**

- **Parte militar das compras:** com `folder_delegation` e `ai_budget`, o plano da IA
  (`war::budget::plan`) vale para o país do jogador, com as compras do Estado e o teto de déficit como
  estão. Se a parte militar chega ao limite, a pasta para ali: ela não aumenta as compras, não sobe o
  teto e não cobra a sobretaxa, que são da Fazenda. Em paz ela anda a cada trimestre; em guerra, a cada
  mês. O registro guarda uma linha por ano, do valor do começo ao de agora.
- **Encomendas de janeiro:** as da IA (`war::ai_orders`), enquanto a alavanca estiver com a pasta. Com
  as pastas ligadas, elas tomam o lugar do botão "Encomendar pela ameaça" (`SetThreatOrders`). As que o
  jogador faz à mão não assumem a alavanca.
- **Programa nuclear:** em janeiro, com `ai_nuclear`, a pasta propõe o programa que a IA começaria,
  pelos mesmos motivos (ameaça, bomba de outro país, guerra entre grandes potências).
- **Tela:** a faixa e a parte militar abrem a aba Forças, com as cinco últimas mudanças; a aba
  Orçamento só tem o link. O selo das encomendas fica na seção delas.
- **Meses de serviço:** em janeiro, com `ai_mobilise` e `reserve_cohorts`, a pasta leva o prazo ao
  esforço militar do país (`war::mobilise`, o *drive*), no passo da IA, e sem ameaça volta ao prazo da
  lei. O jogador muda o prazo nas Agendas, que mostram o custo antes; mudar ali assume a alavanca. País
  com exército voluntário não tem essa alavanca.
- **Lei de conscrição:** a lei que a IA pediria vira proposta em janeiro. Assinar é o comando de
  sempre (`SetLaw`), com ponto de restauração antes.
- **Foco militar da pesquisa:** segue do jogador. Entra com a pasta da Pesquisa, na fatia 5.

**A fatia 4 em detalhe:**

- **Teto de déficit e compras:** com `folder_delegation` e `ai_budget`, o mesmo plano da fatia 3 move as
  três alavancas em um passo só, como em todo país: a Fazenda dá o teto, a Defesa a parte militar
  dentro dele, e a Fazenda compra acima do orçamento da regra só quando a parte militar chegou ao
  limite. O que o jogador assumiu fica como está, e o plano cabe ali.
- **Guerra:** qualquer guerra, até uma revolta colonial, abre o teto de 50 para 100 por mil do PIB por
  ano (`war_deficit`). Com `mobilization_levels`, só do nível 1 de mobilização em diante: em nível 0 o
  exército é o de paz, não há gasto de guerra a cobrir e o teto fica em 50. O dinheiro novo aumenta o orçamento de bens inteiro, então também paga compra
  civil. O freio da dívida e dos juros continua. A tela diz isso, e o registro diz o teto novo e que ele
  se paga com dívida.
- **Fim da guerra:** o teto volta à regra no trimestre seguinte, como na IA, mesmo com a parte militar
  assumida.
- **Folha, salário público, reserva e propaganda:** a IA não tem conta para elas. A pasta segue a conta de
  hoje, e um valor fixado já diz que a alavanca é do jogador.
- **Fora da pasta, por enquanto:** o imposto de renda, que segue o calendário até a DT1; a sobretaxa e o
  fundo do rearmamento em paz, que aumentam imposto e dívida e entram junto com ele (RF1). Em paz,
  portanto, o país do jogador se arma mais devagar que o mesmo país com a IA quando
  `peace_budget_gap` está ligada.
- **Tela:** a faixa abre as alavancas da aba Orçamento, com as três últimas mudanças, e a lista das pastas
  ganha a linha da Fazenda.

## Testes

Toda fatia que mexe em `bf-sim` entra com três hashes iguais aos do `main`: `bf-bench --game` de 10
anos, `rd1` de 10 anos e `rd1` de 101 anos. O bench roda sem jogador. Por isso, ligar a chave no `rd1` não mexe em nenhuma referência, e hash
igual ali não prova que a delegação funciona. As medidas que contam são o teste "jogador com tudo
delegado anda como o mesmo país sem jogador" e o dono jogando.

- Chave desligada: os três hashes iguais aos do `main`.
- Chave ligada e sem jogador: hash igual ao da chave desligada, porque nada muda para a IA. A fatia
  1 é a exceção só se algum país sem jogador tiver taxa fixada, o que nenhuma regra faz hoje.
- Chave ligada, jogador com tudo delegado: as alavancas do país andam como as do mesmo país sem
  jogador, no mesmo mundo.
- Assumir e devolver uma alavanca no mesmo dia não muda o mundo na semana seguinte.
- Uma alavanca assumida não se move, com as vizinhas da pasta se movendo.
- Campanha antiga com valores fixados: abre com o mesmo hash e, ligada a chave, os mantém.
- Campanha antiga em que o jogador trocou de país antes de a chave ligar: os valores fixados pela IA
  ficam como assumidos, o aviso aparece uma vez e "Devolver à pasta" os solta.
- Sair de um país e entrar em outro não deixa alavanca assumida em nenhum dos dois.

## Decisões tomadas

| Código | Pergunta | Decisão do dono, 2026-12-23, 22h20 |
|---|---|---|
| DL1 | A pasta delegada faz sozinha os atos raros (lei de conscrição, embargo, desvalorizar ou deixar o ouro por escolha, programa nuclear)? | Não: propõe nas Agendas e o jogador assina |
| DL2 | A colocação dos títulos (`SetIssuance`) sai do governo quando o banco central é autônomo? | Não: a dívida é do Tesouro; o banco autônomo só deixa de emitir para ele |
| DT1 | O imposto de renda e a autonomia do banco central seguem data ou causa? | Causa. A regra é da calibração; a tela é da interface |
| RF1 | A Fazenda delegada rearma em paz sozinha, com sobretaxa em janeiro e dívida? | Sim, com aviso no registro, mas só quando o imposto de renda entrar na pasta; até lá, não (2026-12-24) |

## Revisão de diversão

O dono aprovou com a condição de avaliar depois se o jogo fica legal. Cada fatia fechada acrescenta
aqui o que ele precisa experimentar jogando. Nada abaixo está decidido:

- Começar com tudo delegado deixa o começo da partida fácil de ler ou sem nada a fazer?
- Perder os juros com o banco autônomo é uma troca que o jogador entende e às vezes quer, ou só um
  controle a menos?
- As propostas nas Agendas chegam na hora certa e em número que dá vontade de ler?
- Uma pasta que gasta por conta própria, como a Defesa, ajuda ou tira do jogador o que ele queria
  decidir?
- "Manter o rumo" basta, ou cada pasta pede diretrizes com efeito visível (cortar gasto, armar, abrir
  o comércio)?
- Seis pastas são muitas?
