# O gargalo de bens de capital (CG1)

Duas chaves, desligadas e neutras (o padrão de 10 anos segue `71d55cda`; o rd1 segue `6ee9ce46` com
88 chaves, `8b65f2f4` com 89 e `1e6dfd64` com as 90 de hoje). **Recomendação: deixar desligadas por
enquanto.** A medida que vale é "Refeito com a poupança conservada"; a anterior saiu do rd1 com o
defeito da poupança e fica como registro.

## O problema

Num estudo da França com o `wage_by_scarcity` (`labour-scarcity.pt-BR.md`), as obras paravam por
falta de método utilizável: a construção pede ferramentas, elas chegavam a um terço do pedido, e a
regra recusa todo método com um insumo comprado abaixo da metade. Duas causas, uma por chave:

- a obra, as compras do Estado e a manutenção entravam no mercado **depois** do comércio. O país
  que precisava de ferramentas para construir não as pedia fora;
- a recusa não olhava o **peso** do insumo. As ferramentas são menos de um centésimo do valor da
  obra, e a falta delas barrava a obra inteira.

## (a) `market_orders_trade`: a encomenda também se busca fora

As compras do Estado, os bens da obra e a manutenção entram na demanda que o comércio vê, só para
os bens comerciáveis. Desligada: entram depois do comércio. O setor de construção não é
comerciável, então a falta dele não muda.

## (b) `method_by_input_loss`: o método se julga pela perda

Um método com insumo comprado abaixo da metade continua utilizável se a produção perdida, pela
fatia de cada insumo no valor do produto, for de até 5 % (`MAX_INPUT_LOSS`, valor de desenho).
A regra só afrouxa a antiga: não recusa nenhum método que ela aceitava. Uma primeira versão, que
também recusava, foi descartada: nos EUA de 1931–32 os casos sem método subiam de 681 para 1 419.

Teste: `crates/bf-sim/tests/input_loss.rs`.

## Medido sobre a base com o defeito da poupança (registro)

O defeito (achado de 2026-12-22): quando um grupo da população muda de tamanho, a poupança dele é
multiplicada pelo tamanho novo sobre o antigo, e isso cria dinheiro. O conserto é a chave
`savings_follow_people` (`state.pt-BR.md`), no perfil rd1 desde 2026-12-22. Com o dinheiro conservado, o
PIB mundial de 2022 do rd1 (com a migração) cai de 116,1 para 104,0 tri. A diferença é maior que a
de qualquer variante abaixo contra o rd1.

Perfil rd1 de 88 chaves, sem a `migration_to_vacancy`; 101 anos, 2 threads, uma trajetória por
variante, sem banda de amostras. O PIB e os erros são de 2022, o último ano da referência; as
independências são até 2025. "Grandes" são as unidades com 5 milhões de habitantes ou mais.

| | hash | PIB mundial (tri; real 133,4) | erro log.: média | mediana | grandes | ponderado | posto | independências / ainda colônia |
|---|---|---|---|---|---|---|---|---|
| rd1 | `048e77ea` | 113,4 | 0,891 | 0,601 | 0,739 | 0,811 | 0,610 | 62 / 26 |
| (a) | `47655167` | 115,7 | 0,929 | 0,646 | 0,760 | 0,807 | 0,584 | 61 / 26 |
| (b) | `0feb7314` | 114,4 | 0,863 | 0,598 | 0,748 | 0,811 | 0,612 | 63 / 25 |
| (a) + (b) | `352de243` | 115,7 | 0,973 | 0,622 | 0,770 | 0,801 | 0,554 | 62 / 25 |
| salário | `456fb11f` | 110,8 | 0,856 | 0,588 | 0,742 | 0,816 | 0,629 | 66 / 20 |
| (a) + salário | `d7dabb19` | 119,1 | 0,901 | 0,653 | 0,755 | 0,813 | 0,603 | 64 / 22 |
| (b) + salário | `4021b328` | 116,3 | 0,921 | 0,614 | 0,762 | 0,832 | 0,611 | 65 / 22 |
| (a) + (b) + salário | `987e29b5` | 118,9 | 0,925 | 0,614 | 0,730 | 0,795 | 0,578 | 66 / 20 |

- **A média simples não decide.** A Islândia (71 mil habitantes) e a Libéria movem quase toda a
  diferença. A queda de (b), de 0,891 para 0,863, é a Islândia (−0,033) e Trinidad (−0,021), menos
  a Libéria (+0,021). Sem a Islândia, (b) tem 0,836 e o rd1 0,831.
- **Nenhuma variante melhora as cinco leituras.** Sem banda, não há melhora provada.

Em 10 anos, com determinismo entre threads e salvar/carregar OK: rd1 + (a) `5363acd5`, rd1 + (b)
`9b434b66`.

### EUA, 1931–32

Estados e tipos somados nos 24 meses: sem método utilizável / obras iniciadas.

| | sem método | obras iniciadas |
|---|---|---|
| rd1 | 681 | 3 911 |
| (a) | 96 | 3 742 |
| (b) | 80 | 3 968 |
| (a) + (b) | 191 | 3 926 |
| (a) + salário | 229 | 2 905 |
| (b) + salário | 481 | 3 188 |
| (a) + (b) + salário | 159 | 3 003 |

As duas chaves tiram quase toda a falta de método, e as obras iniciadas quase não mudam: em
1931–32 não era ela que segurava a obra.

### França

O caso que motivou a CG1 é de 1970 a 2010, e **a França depois de 1965 não vale como leitura**: a
dispensa dos convocados cria nela 51 %, 112 % e 181 % do PIB em 1965, 1975 e 1985. Só o mecanismo
fica: com (a), ferramentas e máquinas passam a ser compradas por inteiro perto do preço de base, e a
construção, que não é comerciável, segue curta (em 1990, um terço do pedido).

### Importar sem pagar

Com `payments_settle` desligada, o comércio não move dinheiro entre países. A (a) pede mais fora, e
ninguém paga por isso. Medido, uma trajetória, com a mesma base:

| | hash | PIB mundial 2022 | média | mediana | grandes | ponderado | posto |
|---|---|---|---|---|---|---|---|
| rd1 + `payments_settle` | `7b9b41af` | 96,3 | 2,028 | 1,301 | 1,566 | 1,185 | 0,274 |
| o mesmo + (a) | `b4788a6d` | 104,1 | 1,518 | 0,839 | 1,102 | 0,947 | 0,504 |

- **Hipótese:** a (a) piora o erro porque a importação não se paga. Com o pagamento, ela melhora as
  cinco leituras contra a sua base, em vez de piorar quatro. É compatível, não prova: a base com
  pagamento já é muito pior.
- **`payments_settle` segue fora do rd1.** `state.pt-BR.md` manda ligá-la só depois de o comércio
  acertar o sinal. Ligada agora, tira 15 % do PIB mundial e piora as cinco leituras. Não foi medida
  junto com `gold_standard` nem `capital_follows_rate`.

**O saldo de bens de capital por país.** Importação líquida de ferramentas, máquinas e equipamento
elétrico, em % do PIB do país (negativo: exporta). É conta sobre a sonda: a semana de janeiro vezes
52, a preço de base, sobre o PIB do ano anterior. Janeiro tem pico de encomendas, e o número pode
estar alto.

| com (a) | 1935 | 1950 | 1960 | 1975 | 1990 | 2010 |
|---|---|---|---|---|---|---|
| EUA | −0,5 | −0,1 | −0,1 | −1,3 | −8,8 | −0,7 |
| Reino Unido | +0,6 | −0,2 | −0,1 | −0,3 | −3,9 | −0,6 |
| Alemanha | −1,4 | −0,3 | −0,2 | −0,9 | −28,8 | −1,7 |
| Japão | −0,8 | −0,1 | +0,8 | −0,3 | −1,2 | −1,7 |
| China | +0,8 | −0,1 | −0,1 | +7,8 | −1,0 | −0,3 |
| Raj | −0,6 | −0,1 | +0,4 | −0,4 | −1,9 | −0,3 |

- Sem a (a), o saldo é praticamente zero nos seis países e nos seis anos, mesmo quando falta:
  em 1935 a China compra 82 % do que pede, o Japão 82 % e o Raj 80 %. Com a (a), os seis compram
  tudo em todos esses anos.
- Com a (a), a Alemanha exporta 29 % do PIB em 1990 sem receber. No mesmo ano a França, com o fundo
  inflado pelo defeito da poupança, importa 46 % do dela (ferramentas e máquinas). O saldo de 1990
  mede também o defeito.
- **O elo com o erro do PIB não aparece aqui.** Quem mais piora com a (a) são a Islândia, Omã e a
  Libéria, sem saldo medido, e não os grandes exportadores. A hipótese segue hipótese.

## Refeito com a poupança conservada

Sobre o rd1 de 90 chaves (`1e6dfd64`): nove rodadas de 101 anos por variante (a de referência e oito
amostras), leituras de 2022.

**Critério, fixado antes dos resultados (2026-12-22).** "Claramente pior": em ao menos uma das cinco
leituras a média das nove é pior que a do rd1, e em nenhuma é melhor, com p < 0,05 por permutação
exata bilateral, corrigido por Holm nas cinco. "Claramente melhor" é o contrário; com as duas coisas,
"mista". (b) + salário só rodava se nenhuma das duas, sozinha, saísse claramente pior.

| Média de nove (p de Holm contra o rd1) | rd1 | salário | (b) | (b) + salário |
|---|---|---|---|---|
| Erro log. do PIB, média | 0,798 | 0,798 (0,98) | 0,803 (1,00) | 0,778 (0,06) |
| mediana | 0,547 | 0,563 (0,06) | 0,560 (0,10) | 0,556 (0,48) |
| grandes | 0,712 | 0,722 (0,46) | 0,726 (0,15) | 0,701 (0,48) |
| ponderado | 0,775 | **0,782, pior (0,006)** | 0,775 (1,00) | 0,795 (0,81) |
| Correlação de posto do PIB por pessoa | 0,638 | **0,665, melhor (0,009)** | 0,648 (0,69) | **0,669, melhor (0,001)** |
| PIB mundial (tri; real 133,4) | 103,9 | 103,2 | 103,4 | 102,6 |
| Pelo critério | | mista | sem diferença provada | claramente melhor |

- **O posto melhora** porque o Panamá sai de 31 para 16 lugares abaixo do real nas duas juntas (12 com
  o salário só), e Omã, Kuwait, Terra Nova e Costa Rica também sobem. São países pequenos.
- **O erro ponderado** piora com o salário só porque países grandes que já estavam baixos caem mais um
  pouco: Índia de 0,44 para 0,43 do PIB real, Japão de 0,49 para 0,47, Alemanha de 0,68 para 0,65,
  colônias britânicas de 0,85 para 0,82.

### A China com o salário ligado

O critério não olha país por país, e aqui isso importa:

- Sem o salário (rd1 e (b)), a China não tem guerra civil em nenhuma das 18 rodadas. Com ele, tem em
  15 das 18, sempre em 1960. É a guerra civil com território (`war.pt-BR.md`): ela começa quando o
  movimento por mudança de regime passa de 40 % e a legitimidade está em 50 % ou menos.
- Em 14 das 15 ela acaba em um ou dois anos e custa pouco: a China termina 2022 com cerca de 0,18 do
  PIB real, como sem ela.
- **Uma das nove de (b) + salário desaba** (`PERMILLE=-4`). O alistamento já tinha vindo em 1937, e o
  exército era quase o dobro. O governo vence no mesmo ano, em 1960 e em 1964, e a revolta volta em
  1968, com 44 milhões mobilizados. A inflação chega a 110 % ao ano e a escola primária obrigatória
  nunca chega. As fábricas caem de 173 mil níveis em 1955 para 80 mil em 2022, e o PIB fica em 0,07 do
  real. É essa rodada que leva o erro ponderado das duas de 0,773 (média das outras oito) para 0,795.
- A China real teve guerra civil, então a guerra em si não é defeito; o desabamento é.

**Por que a China desaba (estudo de 2026-12-22, rd1 de 90 chaves).** O jogo conta o camponês que planta
a própria roça como desempregado. O salário só muda a data em que isso estoura.

1. **A conta que cresce sozinha.** Com 193 milhões de camponeses contados como parados, o "desemprego" da
   China é de 54 %. Desde que a legitimidade passa abaixo de 50 %, por volta de 1950, o movimento por
   mudança de regime ganha uns 4,5 pontos por ano. Por isso a data é sempre 1960, sem evento marcado.
2. **O que o salário muda.** Ele atrasa em cerca de um ano a reforma agrária, que lê a parte dos senhores
   de terra na renda do campo (limiar de 35 %). Há uma faixa estreita: a guerra abre com 40 % de apoio,
   e o governo só cede perto de 41 % (conta minha). Sem o salário o apoio pula a faixa, de 37,4 % em 1958
   para 41,9 % em 1959, e o governo cede. Com ele, cai dentro dela em janeiro de 1960 (40,8 %).
3. **Por que não se desfaz.** A inflação se desfaz: 110 % em 1969, 11 % em 1976. A mobilização não: a lei
   de conscrição sobe de 43 a 48 vezes por rodada e não desce nenhuma, em país nenhum, nas 36 rodadas.
4. **Frequência.** Desaba em 2 de 19 amostras com as duas chaves; em 36 rodadas arquivadas, só na China.
5. **A prova.** Sem contar esse camponês como parado (uma rodada por caso), somem o movimento e a guerra
   civil. A amostra que desabava termina 2021 com PIB de 5 282 bi, contra 2 576 bi.

A chave `own_plot_is_work` corrige a conta, desligada, com o limite dela descrito no próprio documento.

**As duas chaves seguem desligadas** (decisão do dono), até o jogo ter um desemprego de verdade
(`depression.pt-BR.md`) e as nove contra nove serem refeitas.

**Fora destas rodadas, com a pergunta aberta: a (a), `market_orders_trade`.** Ela pede bens fora sem
que ninguém pague enquanto `payments_settle` estiver desligada, então nenhum resultado de hoje a
ligaria. Volta a ser medida quando a `payments_settle` puder entrar no rd1, contra uma base com o
pagamento ligado. O rd1 sem a `migration_to_vacancy` também não se refaz: o dono já decidiu a EW2.

**Pedido para essa medição: contar a munição que chega de fora.** A encomenda de munição do exército é
compra do Estado, então hoje ela entra depois do comércio e nunca é buscada no exterior. Numa guerra, o
país que não fabrica o bastante fica com a falta, mesmo com munição à venda no mundo. Medido em 2026-12-23, no perfil
rd1 com `schools_on_account` e `depot_ammunition`, uma semente, nas oito primeiras semanas de cada guerra (em
unidades de munição):

| guerra | país | pediu | recebeu | |
|---|---|---|---|---|
| 1965 | França | 1,951 mi | 0,597 mi | 31 % |
| 1965 | Argélia | 4 141 | 353 | 9 % |
| 1975 | França | 3,766 mi | 1,405 mi | 37 % |
| 1975 | Argélia | 11 604 | 3 579 | 31 % |

- Nessas semanas havia de 103 a 112 países com munição à venda, com uma oferta de cerca de 1,0 milhão de unidades por
  semana em 1965 e 1,57 milhão em 1975, e nenhum comprador.
- Exemplo: na semana de 18 de janeiro de 1965 a França pede 241 294 e fabrica 42 587, ou 18 % do pedido.
- A rodada mostra o pedido e a oferta que não se encontram. Ela não mede quanto a chave traria, porque preço,
  pagamento, tarifa e bloqueio ainda decidiriam a compra.

Ao medir a (a), registre por país em guerra a munição pedida, a fabricada e a recebida de fora, o estoque do depósito e
quem pagou. Confira também o caso do bloqueio: sem comércio com ninguém, a munição de fora tem de ser zero.

## Para a calibração

- O `machinery_plant` lista `tools` duas vezes (20 e 8) nos métodos `workshop` e `assembly_line`
  (`data/economy/buildings.ron`). Corrigir muda a hash; fica fora da CG1.
- Islândia com 1/400 do PIB real em 2022 e Libéria com 1,6 vez no rd1 e até 22 vezes nas variantes:
  estudar o processo.
