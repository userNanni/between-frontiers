# O gargalo de bens de capital (CG1)

Duas chaves, desligadas e neutras (o padrão de 10 anos segue `71d55cda`; o rd1 segue `6ee9ce46` com
88 chaves, `8b65f2f4` com 89 e `1e6dfd64` com as 90 de hoje). **Sem recomendação de ligar até a base consertada:** tudo
o que está medido aqui saiu do rd1 com o defeito da poupança (abaixo) e se refaz depois do conserto.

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

## Medido sobre a base com o defeito da poupança; refazer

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

## A refazer

Sobre o rd1 de 90 chaves (`1e6dfd64`), com a poupança conservada: rd1, (b) e salário, nove rodadas de
cada (a de referência e oito amostras), com as cinco leituras de 2022. (b) + salário só roda se uma das
duas, sozinha, não sair claramente pior.

**"Claramente pior", fixado antes dos resultados (2026-12-22):** em ao menos uma das cinco leituras a
média das nove é pior que a do rd1, e em nenhuma é melhor, com p < 0,05 por permutação exata
bilateral, corrigido por Holm nas cinco.

**Fora destas rodadas, com a pergunta aberta: a (a), `market_orders_trade`.** Ela pede bens fora sem
que ninguém pague enquanto `payments_settle` estiver desligada, então nenhum resultado de hoje a
ligaria. Volta a ser medida quando a `payments_settle` puder entrar no rd1, contra uma base com o
pagamento ligado. O rd1 sem a `migration_to_vacancy` também não se refaz: o dono já decidiu a EW2.

## Para a calibração

- O `machinery_plant` lista `tools` duas vezes (20 e 8) nos métodos `workshop` e `assembly_line`
  (`data/economy/buildings.ron`). Corrigir muda a hash; fica fora da CG1.
- Islândia com 1/400 do PIB real em 2022 e Libéria com 1,6 vez no rd1 e até 22 vezes nas variantes:
  estudar o processo.
