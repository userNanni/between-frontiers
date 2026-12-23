# Qual porta fecha a obra no país pobre, 1950–1975 (estudo, 2026-12-23)

Pergunta deixada por `land-people.pt-BR.md`: nos países que ficam para trás depois de 1950, o que barra a fábrica
nova? Lucro, insumo, construção ou energia? Nenhuma regra nem dado mudou.

**Resposta curta.** Nenhum dos quatro. A porta que fecha é a da **demanda**: 74 % do valor das obras possíveis para
nela, porque o mercado já tem fábrica parada daquele tipo. Mas essa porta é sintoma. Quando a abrimos à força, o
país constrói mais, as fábricas ficam ainda mais vazias e a renda da China cresce 1,0 % ao ano em vez de 0,8 %. O que
falta é renda para comprar, e a causa dela ainda não está provada.

Cada número traz a origem: **medido** (rodada), **conta** (cálculo deste estudo) ou **fonte**.

## 1. Como foi medido

Rodada `rd1` com `schools_on_account`, 51 anos, uma semente, sobre o main `804efd66`. Uma sonda de leitura anotou, todo mês, cada par
estado × tipo de fábrica e todas as portas fechadas dele. A hash com a sonda é igual à hash sem ela (`857bff4c…`), e
a de 10 anos é a do main (`4fb6152e…`). O código da sonda fica fora do main.

- **Ordem das portas**, a mesma da regra: demanda (uso do tipo no mercado abaixo de 90 %, com as obras da fila
  contadas como paradas), teto (terra, jazida ou limite de níveis), técnica, insumo, mãos, retorno. Depois vêm o
  dinheiro e a fila de construção.
- **Valor** é o custo de um nível a mais em cada par. Um par pequeno pesa pouco.
- Nigéria, Indonésia e Coreia são contadas pelas regiões delas, porque nesta rodada continuam colônias até 1975. A
  Índia é a Índia britânica. As portas de demanda são do mercado inteiro, que nas colônias é o da metrópole.
- As tabelas são de fora do campo. O campo está no fim da seção 2.

## 2. A primeira porta fechada

% do valor, 1950–1975, medido:

| | demanda | teto | técnica | insumo | mãos | retorno | passou todas |
|---|---:|---:|---:|---:|---:|---:|---:|
| China | 84,0 | 8,2 | 1,0 | 0,4 | 0,1 | 1,1 | 5,2 |
| Índia | 79,8 | 12,2 | 1,5 | 0,1 | 0,1 | 0,5 | 5,7 |
| Nigéria | 76,8 | 14,6 | 1,3 | 0,1 | 0,0 | 3,8 | 3,4 |
| Egito | 59,0 | 25,9 | 5,3 | 0,3 | 0,3 | 4,1 | 5,1 |
| Indonésia | 67,0 | 21,8 | 4,7 | 0,3 | 0,2 | 1,5 | 4,5 |
| Turquia | 53,5 | 28,1 | 6,8 | 0,2 | 0,0 | 4,9 | 6,5 |
| Coreia | 74,6 | 18,7 | 2,2 | 0,3 | 0,0 | 1,5 | 2,6 |
| Brasil | 72,0 | 17,7 | 4,7 | 0,1 | 0,1 | 1,6 | 3,8 |
| **total dos 8** | **74,0** | 16,2 | 3,0 | 0,2 | 0,1 | 1,7 | 4,8 |
| **mediana dos países** | **73,3** | 18,2 | 3,5 | 0,3 | 0,1 | 1,6 | 4,8 |

Pesos no total: Índia 25 % (o maior), China 20 %, Brasil 17 %, Indonésia 14 %, Turquia 9 %, Coreia 8 %, Nigéria 4 %,
Egito 3 %.

% dos pares (sem peso), medido:

| | demanda | teto | técnica | insumo | mãos | retorno | passou todas |
|---|---:|---:|---:|---:|---:|---:|---:|
| China | 77,5 | 9,1 | 1,3 | 0,6 | 0,1 | 2,5 | 8,9 |
| Índia | 75,0 | 11,7 | 1,8 | 0,2 | 0,3 | 1,8 | 9,1 |
| Nigéria | 74,0 | 14,9 | 1,7 | 0,1 | 0,0 | 5,1 | 4,1 |
| Egito | 54,7 | 23,3 | 3,8 | 0,7 | 0,7 | 9,2 | 7,6 |
| Indonésia | 68,0 | 18,7 | 3,6 | 0,4 | 0,3 | 2,5 | 6,6 |
| Turquia | 52,9 | 23,3 | 4,3 | 0,3 | 0,0 | 10,0 | 9,2 |
| Coreia | 72,9 | 16,9 | 1,9 | 0,5 | 0,0 | 4,2 | 3,6 |
| Brasil | 70,1 | 14,5 | 3,5 | 0,2 | 0,3 | 4,6 | 6,7 |
| **total dos 8** | **70,7** | 14,6 | 2,5 | 0,4 | 0,2 | 3,8 | 7,7 |

O retorno barra mais pares do que valor: são obras pequenas.

- **Teto** é quase todo mina, poço de petróleo e gás sem jazida: geografia, não atraso.
- **Técnica** é refino de terras raras, borracha sintética e combustível nuclear.
- **Insumo** é explosivo, ferramenta e máquina. Energia elétrica não aparece entre os seis insumos que mais faltam em
  nenhum dos oito.
- **Construção** não é gargalo: o próprio setor de construção é a capacidade parada que mais pesa nos oito, de 11 %
  (China) a 22 % (Turquia) do capital com demanda fechada.
- **Dinheiro** só barra obra na Turquia (9.741 obras contra 14.865 começadas, quase metade do valor que passou nas
  portas) e um pouco no Brasil (828 contra 29.971). Na China, Índia e Egito, zero.

**Se a demanda abrisse**, de 64 % (Nigéria) a 85 % (Turquia) do valor que ela barra não teria outra porta fechada. No
resto, a porta seguinte é o teto (7 a 24 %), o retorno (3 a 14 %, mais na Nigéria, Coreia e Indonésia), o insumo (até
3 %) e as mãos (até 3 %).

**No campo**, a demanda também é a primeira: 80 % do valor no total, mediana 82 %. O Egito é a exceção, com 52 % no
teto: falta terra. O retorno só pesa na Turquia (12 %) e no Brasil de 1950 a 1954 (31 %).

### Ano a ano

% do valor em cada ano, medido: demanda / teto / retorno / passou todas. O que falta para 100 é técnica, insumo e mãos.

| | China | Índia | Nigéria | Egito | Indonésia | Turquia | Coreia | Brasil |
|---|---|---|---|---|---|---|---|---|
| 1950 | 72 / 18 / 2 / 5 | 70 / 17 / 2 / 3 | 75 / 20 / 1 / 2 | 54 / 29 / 4 / 3 | 60 / 27 / 2 / 3 | 33 / 30 / 4 / 21 | 66 / 21 / 3 / 3 | 62 / 23 / 4 / 4 |
| 1951 | 70 / 19 / 2 / 6 | 74 / 16 / 2 / 5 | 74 / 21 / 2 / 1 | 56 / 29 / 4 / 2 | 61 / 27 / 2 / 2 | 35 / 30 / 4 / 21 | 68 / 20 / 3 / 2 | 65 / 23 / 2 / 3 |
| 1952 | 73 / 19 / 2 / 4 | 80 / 13 / 2 / 3 | 74 / 21 / 3 / 1 | 51 / 29 / 5 / 6 | 58 / 27 / 3 / 4 | 37 / 30 / 5 / 19 | 69 / 20 / 3 / 2 | 61 / 21 / 3 / 7 |
| 1953 | 75 / 17 / 2 / 4 | 77 / 13 / 2 / 5 | 75 / 21 / 2 / 1 | 55 / 30 / 4 / 2 | 58 / 27 / 2 / 5 | 39 / 30 / 4 / 19 | 70 / 20 / 2 / 2 | 62 / 21 / 4 / 6 |
| 1954 | 73 / 18 / 2 / 6 | 78 / 13 / 2 / 5 | 76 / 20 / 1 / 1 | 53 / 30 / 5 / 4 | 60 / 27 / 2 / 3 | 41 / 30 / 4 / 17 | 71 / 19 / 2 / 2 | 66 / 21 / 2 / 3 |
| 1955 | 81 / 12 / 2 / 3 | 81 / 12 / 1 / 4 | 72 / 20 / 3 / 3 | 50 / 30 / 6 / 7 | 62 / 27 / 1 / 3 | 43 / 30 / 6 / 13 | 71 / 20 / 1 / 1 | 69 / 19 / 2 / 3 |
| 1956 | 78 / 13 / 2 / 5 | 82 / 12 / 0 / 4 | 79 / 15 / 2 / 3 | 52 / 30 / 6 / 5 | 60 / 27 / 2 / 3 | 45 / 30 / 5 / 12 | 72 / 21 / 2 / 2 | 63 / 20 / 3 / 7 |
| 1957 | 81 / 11 / 2 / 5 | 83 / 13 / 0 / 3 | 79 / 15 / 2 / 2 | 52 / 30 / 6 / 5 | 61 / 28 / 2 / 3 | 49 / 30 / 6 / 7 | 75 / 20 / 2 / 2 | 66 / 20 / 3 / 4 |
| 1958 | 78 / 10 / 2 / 7 | 76 / 13 / 1 / 9 | 76 / 15 / 4 / 3 | 54 / 29 / 4 / 3 | 61 / 27 / 2 / 3 | 54 / 30 / 5 / 4 | 75 / 20 / 2 / 2 | 67 / 20 / 2 / 4 |
| 1959 | 81 / 6 / 1 / 8 | 73 / 13 / 1 / 11 | 75 / 15 / 5 / 4 | 55 / 29 / 6 / 2 | 64 / 25 / 1 / 2 | 52 / 30 / 5 / 5 | 76 / 20 / 2 / 2 | 68 / 20 / 2 / 2 |
| 1960 | 87 / 6 / 1 / 5 | 75 / 15 / 0 / 8 | 77 / 13 / 5 / 5 | 53 / 29 / 6 / 4 | 68 / 22 / 1 / 2 | 55 / 30 / 4 / 3 | 74 / 19 / 2 / 3 | 69 / 20 / 2 / 2 |
| 1961 | 89 / 5 / 0 / 4 | 81 / 13 / 0 / 4 | 77 / 15 / 3 / 4 | 53 / 29 / 5 / 5 | 69 / 21 / 1 / 2 | 51 / 30 / 5 / 6 | 70 / 20 / 2 / 3 | 69 / 20 / 2 / 2 |
| 1962 | 86 / 5 / 0 / 7 | 79 / 13 / 0 / 6 | 77 / 15 / 3 / 3 | 57 / 29 / 5 / 2 | 70 / 19 / 1 / 2 | 55 / 30 / 5 / 3 | 76 / 20 / 1 / 2 | 69 / 19 / 2 / 2 |
| 1963 | 87 / 6 / 1 / 6 | 80 / 13 / 0 / 5 | 79 / 13 / 2 / 5 | 55 / 28 / 6 / 4 | 70 / 19 / 1 / 3 | 55 / 30 / 5 / 2 | 76 / 19 / 1 / 2 | 72 / 17 / 2 / 2 |
| 1964 | 85 / 5 / 0 / 8 | 77 / 14 / 0 / 7 | 81 / 13 / 2 / 3 | 57 / 28 / 5 / 2 | 70 / 21 / 0 / 2 | 49 / 31 / 6 / 7 | 74 / 19 / 1 / 4 | 73 / 17 / 2 / 2 |
| 1965 | 87 / 6 / 1 / 5 | 76 / 14 / 0 / 9 | 77 / 12 / 6 / 4 | 54 / 26 / 6 / 6 | 69 / 22 / 0 / 2 | 55 / 29 / 5 / 4 | 74 / 20 / 2 / 3 | 74 / 15 / 2 / 2 |
| 1966 | 86 / 6 / 0 / 6 | 81 / 13 / 0 / 4 | 77 / 12 / 6 / 4 | 60 / 27 / 4 / 3 | 69 / 20 / 1 / 7 | 58 / 28 / 5 / 2 | 75 / 19 / 1 / 3 | 77 / 17 / 1 / 2 |
| 1967 | 85 / 7 / 0 / 7 | 81 / 14 / 0 / 3 | 78 / 13 / 5 / 3 | 62 / 23 / 5 / 2 | 75 / 20 / 0 / 3 | 59 / 26 / 5 / 2 | 75 / 20 / 1 / 2 | 78 / 16 / 1 / 3 |
| 1968 | 82 / 7 / 0 / 9 | 76 / 13 / 0 / 9 | 77 / 13 / 5 / 4 | 64 / 23 / 5 / 6 | 75 / 16 / 1 / 5 | 60 / 26 / 5 / 2 | 72 / 18 / 2 / 7 | 76 / 16 / 1 / 5 |
| 1969 | 88 / 5 / 0 / 5 | 77 / 11 / 0 / 10 | 77 / 13 / 4 / 5 | 69 / 22 / 3 / 4 | 70 / 18 / 1 / 7 | 60 / 26 / 5 / 2 | 79 / 17 / 1 / 2 | 74 / 16 / 1 / 7 |
| 1970 | 89 / 5 / 0 / 4 | 85 / 9 / 0 / 4 | 78 / 13 / 4 / 3 | 67 / 21 / 2 / 7 | 67 / 18 / 1 / 9 | 61 / 26 / 5 / 1 | 78 / 18 / 1 / 2 | 77 / 16 / 0 / 5 |
| 1971 | 89 / 5 / 1 / 4 | 84 / 9 / 0 / 5 | 78 / 13 / 5 / 4 | 60 / 21 / 3 / 12 | 71 / 18 / 1 / 7 | 60 / 25 / 5 / 2 | 78 / 16 / 1 / 3 | 78 / 17 / 1 / 3 |
| 1972 | 91 / 5 / 2 / 3 | 84 / 10 / 0 / 5 | 78 / 12 / 6 / 3 | 67 / 21 / 2 / 8 | 70 / 18 / 2 / 8 | 61 / 25 / 5 / 2 | 79 / 16 / 1 / 2 | 74 / 17 / 1 / 6 |
| 1973 | 91 / 5 / 1 / 2 | 86 / 9 / 0 / 4 | 78 / 12 / 6 / 3 | 73 / 20 / 1 / 4 | 72 / 18 / 1 / 7 | 65 / 25 / 5 / 2 | 75 / 16 / 2 / 5 | 75 / 15 / 1 / 7 |
| 1974 | 87 / 6 / 2 / 4 | 82 / 9 / 0 / 7 | 76 / 12 / 4 / 6 | 67 / 21 / 2 / 9 | 69 / 19 / 2 / 9 | 65 / 25 / 5 / 2 | 78 / 16 / 1 / 3 | 81 / 14 / 1 / 3 |
| 1975 | 90 / 5 / 2 / 3 | 86 / 9 / 0 / 4 | 78 / 11 / 3 / 6 | 64 / 22 / 2 / 10 | 69 / 19 / 4 / 6 | 66 / 24 / 5 / 3 | 80 / 16 / 1 / 2 | 82 / 13 / 0 / 3 |

A demanda fecha mais nos anos 70 que nos anos 50 em todos. A Turquia, que cresce mais, começa com 33 % e chega a 66 %.

## 3. Causa ou sintoma

### O retorno, onde ele fecha, é salário

Nos pares em que o retorno é a primeira porta (medido): com metade do salário passariam 61 a 85 %; com o preço do
produto na base, 3 a 39 %; com o insumo na base, até 4 %; com o juro pedido no mínimo, até 1 %. O salário é 21 %
(China e Índia) a 68 % (Nigéria) do valor do produto. A porta é pequena, então isso não explica o atraso.

### A demanda

Nos pares com a demanda fechada, com peso do capital (medido):

- **Uso:** 65 % (China) a 79 % (Egito) da capacidade.
- **Não é concorrência de fora.** A importação líquida é zero ou negativa em todos.
- **O preço quase não cai.** Ele responde ao que sobra na semana, não à fábrica parada. A fábrica corta o uso até
  sobrar só 3 %, e com 3 % de sobra o preço industrial fica em 97 a 98 % da base com um quarto a um terço da
  capacidade parada. Ferrovia e porto são a exceção: 67 a 85 % da base.
- **A fila sozinha** fecha a porta em 7 a 10 % dos casos.

### Três experiências

Para saber se a porta é causa, mudamos uma coisa de cada vez no código de estudo, no mundo inteiro, com duas sementes
por caso. Nenhuma é proposta de regra. Renda por pessoa em 1975 contra a base, %, medido:

| | preço cai 4 vezes mais | porta abre com 70 % de uso | 95 % do lucro às famílias (hoje 75 %) | diferença entre as duas sementes da base |
|---|---:|---:|---:|---:|
| China | +7,2 | +11,7 | −2,3 | 0,0 |
| Índia | +5,0 | +16,5 | +2,7 | 0,2 |
| Nigéria | +12,4 | +13,4 | +0,9 | 1,7 |
| Egito | +2,1 | −10,7 | −2,7 | 0,4 |
| Indonésia | +2,1 | +7,1 | −3,5 | 0,8 |
| Turquia | +2,9 | −4,0 | −3,0 | −0,5 |
| Coreia | −7,1 | +24,0 | −2,0 | 1,9 |
| Brasil | −0,7 | +3,7 | −5,3 | −1,6 |
| **total dos 8** | +4,5 | +11,1 | −1,0 | 0,1 |
| **mediana** | +2,5 | +9,4 | −2,5 | |
| mundo | +5,9 | +0,5 | −2,0 | |

O país que mais pesa na mudança do PIB é a China no preço e a Índia nas outras duas.

- **A porta regula a si mesma.** Com a porta em 70 % em vez de 90 %, o capital dos tipos usados abaixo de 70 % sobe de
  23 para 58 % do total dos oito, e a demanda continua a primeira porta em 78 % do valor na China e 76 % na Índia. O
  país constrói até encher a folga nova e para de novo. Demanda fechada é o estado de repouso da regra: a parcela
  fechada, sozinha, não diz que um país está travado.
- **O preço rígido custa pouco:** a China passa de 0,8 para 1,0 % ao ano.
- **Lucro guardado não é o problema:** dar mais dele às famílias não ajuda.

### O que sobra

O país investe no ritmo em que a renda cresce, e a renda por pessoa cresce pouco. A porta das mãos quase nunca fecha:
há gente sobrando sempre. **Hipótese, não medida:** a sobra de braço segura o salário, o salário baixo segura a compra,
e a fábrica fica parada. É a mesma sobra que as GT1 a GT4 tratam no campo. Uma rodada com a GT2 diria se é isso.

## 4. O que a fonte diz

Crescimento da renda por pessoa, 1950–1975, % ao ano. Jogo: medido. Fonte: conta sobre o Maddison Project 2023.

| | jogo | fonte |
|---|---:|---:|
| China | 0,8 | 2,8 |
| Índia | 1,1 | 1,5 |
| Nigéria | 2,7 | 2,2 |
| Egito | 2,1 | 1,8 |
| Indonésia | 1,8 | 2,5 |
| Turquia | 2,9 | 4,1 |
| Coreia | 1,0 | 6,1 |
| Brasil | 2,3 | 4,4 |

A distância grande está na Coreia e na China, e em segundo lugar no Brasil. Índia, Nigéria e Egito ficam perto.

Fábrica parada em país pobre é real, mas o motivo na fonte é outro:

- **Índia, 1961–1971:** uso médio perto de 53 % da capacidade industrial. O autor põe o limite na oferta (matéria-prima
  e controles do governo), não na falta de comprador (Samuel, 1973, lido no resumo). No jogo, o insumo barra 0,1 % na
  Índia.
- **Índia, tecido de algodão:** 87 a 98 % entre 1951 e 1970, pela medida de tendência dos picos (Sastry, 1980, em
  Winston, 1984). O número muda muito com o ramo e com a medida.
- **Coreia, 1962–1971:** perto de metade do aumento dos serviços do capital veio de usar mais as máquinas que já
  existiam (Kim e Kwon, em Winston, 1984).
- Não achamos série aberta de uso da capacidade para a China, o Egito, a Turquia, a Indonésia ou o Brasil de 1950 a
  1975 na mesma medida. As horas de máquina por ano que Winston reúne não se comparam com o uso do jogo.

## 5. O que é dependência política

Não é meta de calibração; fica anotado:

- **China:** o plano central investia sem esperar comprador. A regra privada do jogo espera.
- **Índia:** licença de indústria e de importação, que segura o insumo.
- **Coreia, Nigéria e Indonésia:** não ficam independentes nesta rodada. A Coreia perde a política de exportação dos
  anos 60, e a demanda dela é a do mercado japonês.

## 6. Decisão

Nenhuma. Afrouxar a porta da demanda ou o preço não é conserto: o ganho em 25 anos (até
17 % na Índia e 12 % na China) é pequeno perto da distância, e a porta larga mais que dobra o capital pouco usado. O
próximo passo útil é medir a hipótese da seção 3 quando a GT2 tiver resposta.

**Limites.** As portas vêm de uma semente; as experiências, de duas. Elas mudam o mundo todo de uma vez, e parte do
ganho de um país pode vir de fora. A sonda não mediu os países ricos.

## Fontes

- Bolt, J. e van Zanden, J. L. (2024), Maddison Project Database 2023, CC BY 4.0, pela
  [Our World in Data](https://ourworldindata.org/grapher/gdp-per-capita-maddison-project-database).
- Samuel, P. (1973), estudo do IIM Ahmedabad sobre crescimento e uso da capacidade industrial na Índia, 1960–71:
  [resumo](https://ideas.repec.org/p/iim/iimawp/wp00094.html).
- Winston, G. C. (1984), *The Utilization of Capital in Developing Countries: A Survey of Empirical Estimates*,
  [UNIDO/IS.469](https://downloads.unido.org/ot/48/56/4856690/10001-15000_13574.pdf); traz as tabelas de Sastry (1980)
  e de Kim e Kwon.
