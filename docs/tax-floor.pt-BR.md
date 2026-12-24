# O imposto que baixa e não volta (ES1)

Diz quantos países terminam abaixo da carga histórica de impostos, quanto isso pesa, por que
acontece com os Estados Unidos, e o que a opção C precisa ter. Nasceu de `docs/land-people.pt-BR.md`, seção 5.

## 1. A regra de hoje

Em janeiro, `yearly_taxes` (`crates/bf-sim/src/econ/public.rs`) corrige a carga histórica do país por um fator que
começa em 1,00, com piso de 0,60 e teto de 2,20:

- **sobe** 0,10 se o juro passa de 25 % da receita ou o caixa fica negativo, e 0,05 se o juro passa de 12 %;
- **desce** 0,05 se o juro é menor que 4 % da receita, a dívida é menor que 40 % do PIB e o caixa passa de 37,5 %
  da receita de um ano (quatro meses e meio).

Depois que o caixa volta ao normal, nada leva o fator de volta a 1,00.

## 2. Quantos países, e quanto pesa

Fator lido em junho de cada ano, país a país, no perfil `rd1` com `schools_on_account`. **É uma semente só.** A
rodada de 60 anos repetiu a hash da rodada guardada. A de 101 anos dá os mesmos números até 1984.

"Perdido" é conta nossa sobre o fator lido: o imposto que o mesmo PIB daria com o fator em 1,00, menos o cobrado.
Não conta o que o imposto maior mudaria na economia. "Mediana" é a perda do país do meio, em % do PIB dele.

**Rodada de 60 anos**

| Ano | Países abaixo | Parte do PIB mundial | Perdido, % do PIB mundial | Mediana | Quem mais pesa no perdido |
|---|---:|---:|---:|---:|---|
| 1950 | 17 de 105 | 0,5 % | 0,02 | 0 | Nova Zelândia 59 % |
| 1965 | 51 de 127 | 5,4 % | 0,14 | 0 | Tchecoslováquia 19 %, Canadá 16 %, Austrália 12 % |
| 1984 | 59 de 140 | 5,5 % | 0,26 | 0 | Tchecoslováquia 15 %, Suíça 12 %, Canadá 11 %, Suécia 11 % |

**Rodada de 101 anos**

| Ano | Países abaixo | Parte do PIB mundial | Perdido, % do PIB mundial | Mediana | Quem mais pesa no perdido |
|---|---:|---:|---:|---:|---|
| 2000 | 65 de 141 | 27,4 % | 2,16 | 0 | Estados Unidos 70 %, Alemanha 16 % |
| 2010 | 84 de 141 | 39,3 % | 2,73 | 2,7 % | Estados Unidos 52 %, Reino Unido 12 %, Alemanha 11 % |
| 2025 | 113 de 141 | 72,4 % | 6,40 | 7,2 % | União Soviética 27 %, Estados Unidos 23 %, Reino Unido 9 %, França 7 % |

- Até 1984 é um problema de países pequenos e médios (o maior é o Canadá). Depois chega às maiores economias.
- Dos 115 países que algum dia ficaram abaixo da carga histórica, só 5 subiram depois do ponto mais baixo: Letônia,
  Estônia, Tuva, Brunei e Catar.
- **Sem leitura:** Angola, Benin, Burkina Faso, Guiné, Mali, Moçambique, Mauritânia, Níger e Chade. Eram colônias em
  1925, viram países no meio da rodada, e a sonda não os lia. Ficam fora das duas tabelas.

## 3. Por que os Estados Unidos chegam ao piso

Média dos doze meses do ano, em % da receita, na rodada de 101 anos. O caixa é sobre a receita de um ano.

| Ano | Compras do Estado | Juro | Saldo | Caixa | Fator |
|---|---:|---:|---:|---:|---:|
| 1970 | 89,9 | 2,6 | +0,2 | 24,7 | 1,00 |
| 1976 | 92,0 | 2,6 | −2,1 | 34,3 | 1,00 |
| 1980 | 90,9 | 1,8 | +0,7 | 32,6 | 1,00 |
| 1984 | 89,2 | 1,9 | +2,3 | 38,1 | 1,00 |
| 1986 | 82,2 | 1,9 | +8,7 | 40,1 | 0,90 |
| 1988 | 90,6 | 2,3 | −1,4 | 46,1 | 0,80 |
| 1992 | 92,1 | 2,8 | −6,5 | 38,3 | 0,60 |
| 1996 | 91,3 | 3,2 | −6,2 | 24,9 | 0,60 |
| 2000 | 91,9 | 4,3 | −7,9 | 25,0 | 0,60 |

1. **Não foi receita acima da história.** O fator ficou em 1,00 até 1984.
2. **O gasto ficou um pouco atrás da receita.** As compras do Estado caíram de 92 % para 89 % da receita entre 1976 e
   1984, e o caixa passou da linha de 37,5 %. Não separamos por que as compras ficaram atrás.
3. **O corte se sustenta sozinho.** A linha compara o caixa com a receita, e cada corte diminui a receita. Em 1992 o
   caixa ainda passava da linha, já com déficit de 6,5 % da receita.
4. **Nada traz o imposto de volta.** De 1994 a 2000 o caixa está no nível de reserva e o déficit fica entre 6 % e
   8 % da receita. O fator só subiria com o juro acima de 12 % da receita, e ele está perto de 4 %.

A Alemanha chega ao piso no mesmo ano. O fator dela sobe a 1,20 em 1929, começa a cair em 1981 e fica abaixo de 1,00 a partir de
1985, com o caixa entre 46 % e 52 % da receita de 1982 a 1990.

## 4. O desenho da opção C

As opções estão em `docs/land-people.pt-BR.md`, seção 6. A recomendada é a C, em chave própria, desligada até medir.
Ela tem duas partes:

- **a volta:** quando o caixa deixa de sobrar, o fator sobe 0,05 por ano até 1,00. Cobre os Estados Unidos de 1994 a
  2000;
- **o gatilho do corte:** comparar o caixa com o PIB ou com o gasto do Estado, e não com a receita. Assim o corte
  não puxa o corte seguinte.

**Nada disto foi medido.** Se a opção for aprovada, a medida compara a C com o gatilho de hoje e a C com o gatilho
novo, contra a regra atual, com mais de uma semente, e mostra o total, a mediana e o país que mais pesa.

## 5. A regra: `taxes_climb_back` (desligada; ligada no perfil rd1)

O dono escolheu a C em 2026-12-23. Com a chave ligada, `yearly_taxes` muda em dois pontos, só para quem está
abaixo da carga histórica:

- **o gatilho do corte** compara o caixa com a receita que as alíquotas históricas dariam nesse ano (a receita
  dividida pelo fator). Essa medida acompanha o PIB e não encolhe com o corte. A linha continua em 37,5 %;
- **a volta:** quando o caixa cai ao nível da reserva (13 semanas, 25 % dessa mesma receita), o fator sobe 0,05 por ano
  até 1,00. Entre as duas linhas nada muda, para o imposto não subir e descer a cada ano.

Não há constante nova nem campo novo no save. O juro caro e o caixa negativo continuam subindo o imposto como antes.

**Na tela.** O painel do orçamento já mostra a correção fiscal da regra ("× 0,80"), que é o fator.

### Medida

101 anos × 3 pares, perfil `rd1` com `schools_on_account` e **sem `depot_ammunition`**. O critério foi escrito antes de rodar.

| Critério | Pedido | Medido | |
|---|---|---|---|
| Desligada | igual às hashes de referência | igual | passa |
| Países abaixo da carga histórica em 2010, parte do PIB mundial | menos da metade dos 39 % de hoje | 40,1 % → 38,4 % | **falha** |
| Estados Unidos | voltam a 1,00 entre 1994 e 2010 | 0,80 em 2000, 0,95 em 2010; 1,00 em 2017 ou 2018 em dois pares, 0,95 até o fim no outro | **falha** |
| Ninguém passa de 1,00 pela regra | teste | passa | passa |
| O fator não troca de sinal toda hora | menos de um país em dez com mais de 5 inversões em 30 anos | 1 de 153, 0 de 154 e 0 de 153 em 1996–2025 (Butão) | passa |

O item que falha conta um país inteiro mesmo com o fator em 0,95. O que o corte tira do Tesouro cai
para menos da metade. "Perdido" é a mesma conta da seção 2, média dos três pares:

| Ano | Parte do PIB abaixo, sem → com | Perdido, % do PIB mundial, sem → com | Mediana dos países, com | Quem mais pesa no perdido, com |
|---|---:|---:|---:|---|
| 1984 | 5,1 → 0,3 | 0,26 → 0,01 | 0 | Noruega |
| 2000 | 27,0 → 23,2 | 2,17 → 1,07 | 0 | Estados Unidos, 71 % |
| 2010 | 40,1 → 38,4 | 2,86 → 1,16 | 0 a 0,5 % do PIB (sem a regra, 2,5 %) | Reino Unido, 22 a 28 % |
| 2025 | 71,7 → 58,9 | 6,39 → 2,26 | 2,3 a 2,4 % do PIB (sem a regra, 7,3 %) | União Soviética, 15 a 24 % |

Por que a volta demora: o corte começa com o caixa em 37,5 % da receita e a subida só com ele em 25 %. Os Estados
Unidos param de cortar em 0,80 em vez de 0,60, e o caixa leva de dez a quinze anos para chegar à reserva.

**No resto do mundo** (com menos sem; três pares, |t| precisa passar de 4,3):

| Ano | População | Renda por pessoa | Dívida pública, pontos do PIB mundial |
|---|---:|---:|---:|
| 1984 | −0,02 % (t −0,7) | +0,55 % (t 1,3) | −0,5 (t −4,8) |
| 2010 | −0,10 % (t −3,6) | +1,57 % (t 13,7) | −2,9 (t −34) |
| 2025 | −0,12 % (t −4,4) | +2,83 % (t 12,8) | −5,5 (t −88) |

A mediana da renda por pessoa muda +0,25 % em 2010 e +0,19 % em 2025; a da população, 0. Quem mais pesa no PIB são os
Estados Unidos em 2010 (+5,4 % de renda por pessoa) e a União Soviética em 2025 (+8,5 %).

### Segunda versão, com a volta na linha do corte: medida e não adotada

A volta passou a começar assim que o caixa sai da linha do corte (37,5 %), sem esperar a reserva. O critério é o mesmo.
101 anos × 3 pares, no `rd1` do main `97b888d2` (hash de 10 anos `f75f67e5…`, já com `depot_ammunition`) mais
`schools_on_account`. O código está no ramo `feat/taxes-climb-back-2` e não entrou no main.

| Critério | Pedido | Previsto | Medido | |
|---|---|---|---|---|
| Desligada | igual às hashes de referência | igual | igual | passa |
| Países abaixo da carga histórica em 2010, parte do PIB mundial | menos da metade dos 39 % | perto de 25 % | 43,8 % → 36,7 % | **falha** |
| Estados Unidos | voltam a 1,00 entre 1994 e 2010 | entre 1992 e 1996 | em 2010 num par, 2011 e 2012 nos outros | **falha** em dois de três |
| Ninguém passa de 1,00 pela regra | teste | passa | passa | passa |
| O fator não troca de sinal toda hora | menos de um país em dez com mais de 5 inversões em 30 anos | perto de 10 em 153 | 79 de 153, 72 de 154 e 72 de 153 em 1996–2025 | **falha** |

O fator sobe um ano e desce no outro em metade dos países: com uma linha só, o passo de 0,05 leva o caixa de um lado para o
outro dela. Os Estados Unidos ficam entre 0,75 e 0,95 de 1989 a 2009. As duas linhas da primeira versão evitavam isso.

As duas versões lado a lado, média dos três pares. As bases não são a mesma: a primeira foi medida sem `depot_ammunition`.

| | Primeira, sem → com | Segunda, sem → com |
|---|---:|---:|
| Parte do PIB abaixo, 2000 | 27,0 → 23,2 | 26,5 → 22,6 |
| Parte do PIB abaixo, 2010 | 40,1 → 38,4 | 43,8 → 36,7 |
| Parte do PIB abaixo, 2025 | 71,7 → 58,9 | 71,4 → 48,3 |
| Perdido, % do PIB mundial, 2000 | 2,17 → 1,07 | 2,11 → 0,91 |
| Perdido, % do PIB mundial, 2010 | 2,86 → 1,16 | 2,91 → 1,04 |
| Perdido, % do PIB mundial, 2025 | 6,39 → 2,26 | 6,22 → 1,49 |
| Países com mais de 5 inversões em 1996–2025 | 0 a 1 | 72 a 79 |
| Renda por pessoa do mundo, 2010 | +1,57 % (t 13,7) | +1,34 % (t 2,1) |
| Dívida pública em 2010, pontos do PIB mundial | −2,9 (t −34) | −2,7 (t −8,4) |
| População do mundo, 2010 | −0,10 % (t −3,6) | −0,17 % (t −2,7) |

Com |t| abaixo de 4,3 a diferença não se separa do ruído de três pares. Na segunda versão, a mediana dos países em 2010 é
0 no perdido, +0,74 % na renda por pessoa e −0,03 % na população. Quem mais pesa no perdido de 2010 muda com o par
(Estados Unidos 28 %, Reino Unido 22 %, Alemanha 25 %); na renda, os Estados Unidos (+3,6 %).

### Primeira versão medida de novo, com `depot_ammunition`, e ligada no `rd1`

O dono decidiu em 2026-12-23 ligar a primeira versão no `rd1`, sabendo que o item 2 falha, se o perdido de 2010 e de 2025
continuasse abaixo da metade e o imposto não oscilasse. Medida no main `422137fc` (hash de 10 anos do `rd1` `f75f67e5…`)
mais `schools_on_account`, 101 anos × 3 pares, média dos três:

| Item | Pedido | Previsto | Sem → com | |
|---|---|---|---|---|
| Parte do PIB mundial abaixo da carga em 2010 | menos da metade dos 39 % | perto de 38 % | 43,8 % → 45,2 % | **falha**, pior que na primeira medida |
| Estados Unidos | 1,00 entre 1994 e 2010 | – | 1,00 em 2016, 2017 e 2024 | **falha** |
| Mais de 5 inversões em 1996–2025 | menos de um país em dez | no máximo 2 | 0, 1 (Butão) e 0 | passa |
| Perdido em 2010, % do PIB mundial | menos da metade | 1,2 | 2,91 → 1,28 | passa |
| Perdido em 2025, % do PIB mundial | menos da metade | 2,3 | 6,22 → 2,10 | passa |

Por que o primeiro item não cai (medido nas mesmas rodadas): ele conta o PIB inteiro de quem está em 0,95. Em 2010, a parte do
PIB mundial em países abaixo de 0,80 cai de 29,7 % para 5,9 %, e a dos que estão em 0,95 sobe de 5,2 % para 24,2 %; os
Estados Unidos estão em 0,95 nos três pares. A previsão desse item errou.

Em 2010 a renda por pessoa do mundo sobe 1,56 % (t 8,2; mediana +0,33 %; Estados Unidos +6,8 %) e a dívida cai 2,8 pontos do PIB
(t −14,7). A população muda −0,07 % (t −2,7, dentro do ruído).

## 6. O imposto que subiu também desce: `taxes_come_down` (desligada)

O fator sobe quando o juro aperta, e depois fica preso. A descida pede o caixa acima de 37,5 % da receita do ano, mas
a obra pública gasta o que passa da reserva de 13 semanas (25 %), então o caixa para perto dela. Numa rodada do
`rd1` (1925 a 1995, medido em 2026-12-24), 63 países ficam mais de 20 anos seguidos acima de 1,00, e em 62 % desses
anos o juro, a dívida e o caixa na reserva já não pedem imposto alto.

Com a chave ligada, quem está acima de 1,00 desce 0,05 por ano e para em 1,00 quando:

- o juro leva menos de 4 % da receita;
- a dívida é menor que 40 % do PIB;
- o caixa está na reserva, com uma semana de folga (12 das 13 semanas), porque ele oscila em volta dela.

As duas primeiras condições já valiam. Abaixo de 1,00 nada muda. Não há campo novo no save. O passo e a reserva são
os que o jogo já usa, sem fonte histórica; usar a reserva como gatilho da descida, com uma semana de folga, é escolha nossa.

### Medida

O critério foi escrito antes da primeira rodada. Foram quatro pares de 101 anos no `rd1` e quatro no `rd1` com as três
chaves das colônias (`colony_port_held`, `colony_fights_on`, `colonial_war_any_day`), em 2026-12-24. Médias dos quatro
pares; onde há seta, sem a chave → com ela.

| Item | Limite | `rd1` | `rd1` com as três chaves | |
|---|---|---|---|---|
| 1. chave desligada | mesmo hash nas quatro referências | igual | não se aplica | passa |
| 2. países mais de 20 anos seguidos acima de 1,00, até 1995 | ≤ 30 no `rd1`, ≤ 32 com as três chaves | 62,3 → 18,5 | 63,8 → 18,5 | passa |
| 3. países em vaivém | ≤ 5 | 1,75 | 1,25 | passa |
| 4. anos com caixa negativo | ≤ +1 ponto | +0,003 | −0,006 | passa |
| 5. PIB mundial de 1950 | ±1 % | −0,24 % | −0,26 % | passa |
| 5. PIB mundial de 1995 | ±1 %, com no máximo um par fora | −0,75 %; pares −0,08, −0,22, **−1,27, −1,42** | −0,97 %; pares −0,79, **−1,20, −1,31**, −0,57 | **reprova** |
| 5. dívida mediana | ≤ +5 pontos do PIB | +0,8 | +0,7 | passa |
| 6. fator do Congo em 1975 | ≤ 1,05 | não se aplica | 1,29 → 1,00 | passa |

**Reprovada no item 5**, nos dois perfis: dois pares de quatro ficam fora de ±1 % em 1995. A chave fica desligada, e o
critério não muda depois da medida.

- **O tamanho da perda.** Só em 1995 a diferença não se separa do ruído. Mas ela é negativa nos oito pares em 1972, 1975,
  1978, 1981 e 1996, com o pior ponto em 1975 (−1,1 %), e some depois de 2010. Por isso foi lida como efeito real e
  passageiro.
- **De onde ela vem (medido).** Do Reino Unido, com −5 a −7 % do PIB dele em 1995 em sete dos oito pares, e da China,
  com −3 a −5 %. Os dois passam o século a 1,15 sem a chave e a 1,00 com ela. Em 1995 o Estado compra a menos 1,4 ponto
  do PIB no Reino Unido e 0,4 na China.
- **A causa do PIB menor é deduzida**, não lida no código nem medida: o Estado compra menos, e o corte do imposto não
  repõe essa demanda.

Ficam abertos:

- **O defeito de origem.** Sem a chave, 62 a 64 países seguem presos acima de 1,00, e o Congo fica em 1,29 com as três
  chaves das colônias.
- **Reino Unido e China.** Falta ler para onde vai o dinheiro que o Estado deixa de arrecadar: com imposto mais baixo
  o PIB devia ao menos se manter, e cai.
