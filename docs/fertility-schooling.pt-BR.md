# Natalidade e escola

Pergunta: a queda de nascimentos do jogo acompanha a escolaridade no ritmo das fontes?

**Resposta curta.** No total, sim: entre 1950 e 2015 os nascimentos caem quase o mesmo por ponto de
alfabetização no jogo e no mundo. Mas o jogo põe na escola quase toda a causa. Abrir escola derruba
a natalidade cerca de **três vezes** mais do que nas fontes que separam o efeito da escola do resto.
O erro aparece em dois lugares: na África, onde o jogo cai cedo demais, e em toda regra nova que
abre escola, que tira gente demais do mundo.

Estudo em documento: nenhuma regra e nenhum número do jogo mudou. A regra de hoje está em
[population.pt-BR.md](population.pt-BR.md), "Fecundidade".

## Como foi medido

- **Unidade:** filhos por mulher (TFR) por **ponto percentual de alfabetização adulta**. 0,08 quer
  dizer que 10 pontos a mais de alfabetização vêm com 0,8 filho a menos.
- **Mundo:** `data/history/` (`fertility.csv`, `literacy.csv`, `vital.csv`, `maddison.csv`,
  `population.csv`; licenças em `data/history/SOURCES.md`). Os países de hoje foram juntados nos
  territórios de 1925 do jogo com `tools/history/mapping.csv`, com peso pela população. O território
  só entra se os países com dado somam 80 % da gente dele. Falha de até 24 anos entre duas medidas
  de alfabetização é preenchida em linha reta; nas pontas vale a medida mais próxima, até 6 anos.
- **Jogo:** rodadas guardadas, perfil `rd1` com `schools_on_account` ligada. O período
  1950–1984 é a média de 5 sementes de 60 anos. Os períodos que vão a 2015 e a tabela de nível saem
  de **uma rodada só** de 101 anos, de um binário anterior: não dá para dizer quanto do número é
  acaso.
- **Total** é a soma da queda de filhos dividida pela soma da alta da alfabetização, com peso pela
  população do jogo. **Mediana** é entre territórios em que a alfabetização subiu 8 pontos ou mais.

## 1. O ritmo total está perto do real

| Período | Territórios | Total, mundo | Total, jogo | Mediana, mundo | Mediana, jogo | Quem mais pesa |
|---|---:|---:|---:|---:|---:|---|
| 1950–1984 | 38 | 0,089 | 0,083 | 0,066 | **0,137** | China, 40 % da gente: 0,152 no mundo, 0,079 no jogo |
| 1975–2015 | 26 | 0,109 | 0,106 | 0,116 | 0,117 | Raj, 51 %: 0,096 e 0,098 |
| 1950–2015 | 54 | 0,074 | 0,089 | 0,072 | 0,097 | China, 39 %: 0,086 e 0,085 |

O total de 1950–1984 engana: sem a China e o Raj ele é 0,059 no mundo e **0,119** no jogo. A China
real caiu mais do que a escola explica, por política de natalidade, e isso esconde que o resto cai
depressa demais no jogo. Em 1950–2015, sem os mesmos dois: 0,066 e 0,107.

### Por grupo, 1950–2015

| Grupo | n | Total, mundo | Total, jogo | Mediana, mundo | Mediana, jogo | Quem mais pesa (parte do grupo) |
|---|---:|---:|---:|---:|---:|---|
| Ásia oriental | 3 | 0,086 | 0,085 | 0,086 | 0,085 | China (99 %): 0,086 e 0,085 |
| Ásia do sul | 4 | 0,065 | 0,075 | 0,063 | 0,059 | Raj (97 %): 0,065 e 0,075 |
| Sudeste asiático | 3 | 0,052 | 0,100 | 0,120 | 0,118 | Índias Holandesas (68 %): 0,036 e 0,090 |
| Oriente Médio e norte da África | 10 | 0,064 | 0,084 | 0,060 | 0,077 | Egito (30 %): 0,072 e 0,094 |
| África subsaariana | 5 | 0,032 | **0,080** | 0,028 | **0,081** | Etiópia (29 %): 0,043 e 0,048 |
| América Latina | 20 | 0,104 | 0,133 | 0,100 | 0,136 | Brasil (33 %): 0,098 e 0,137 |
| Europa ocidental | 4 | 0,077 | 0,157 | 0,066 | 0,156 | Itália (50 %): 0,102 e 0,159 |
| Europa oriental | 3 | 0,067 | 0,157 | 0,068 | 0,158 | Romênia (73 %): 0,068 e 0,158 |
| Oceania (colônias) | 2 | 0,040 | 0,071 | 0,153 | 0,147 | colônias da Austrália (89 %): 0,035 e 0,067 |

Na Europa o motivo é outro. São os poucos países em que a alfabetização ainda subia, e o jogo os
deixa em 1950 com filhos demais: 4,18 por mulher na Europa ocidental desta tabela, contra 2,57. A
queda que já tinha acontecido na história acontece depois no jogo, e por isso parece mais íngreme.

### O nível: filhos por mulher, todos os territórios com dado de fecundidade (95)

| Grupo | 1950, mundo / jogo | 1984, mundo / jogo | 2015, mundo / jogo | Quem mais pesa na distância em 2015 |
|---|---:|---:|---:|---|
| Mundo | 4,95 / 5,20 | 3,66 / 3,70 | 2,52 / 2,26 | China, +1,48 (31 %) |
| África subsaariana | 6,32 / 6,37 | 6,15 / **4,47** | 4,56 / **2,09** | colônias britânicas, −2,63 (66 %) |
| Ásia oriental | 5,53 / 5,41 | 2,50 / 4,01 | 1,63 / 2,97 | China, +1,48 (95 %) |
| Ásia do sul | 5,91 / 6,01 | 4,88 / 4,53 | 2,55 / 2,51 | Afeganistão, −2,79 (66 %) |
| América Latina | 5,89 / 5,85 | 3,82 / 2,77 | 2,07 / 1,76 | México, −0,39 (24 %) |
| Oriente Médio e norte da África | 6,85 / 6,42 | 5,54 / 5,37 | 2,92 / 1,95 | Egito, −1,74 (44 %) |

A mediana da distância entre os 95 territórios é −0,02 em 1950, −0,31 em 1984 e −0,02 em 2015. A
média do mundo fecha porque a China (filhos demais) compensa a África (filhos de menos). Na China a
diferença é política de Estado e não é meta.

## 2. O efeito só da escola é forte demais

### No jogo

Medido com pares de rodadas iguais, com e sem `schools_on_account`, 5 sementes, lidos em 1984. Entram
os 45 territórios (de 96) em que a regra subiu a alfabetização 2 pontos ou mais em 1964 e em 1984.

| Filhos a menos por ponto | Total | Mediana |
|---|---:|---:|
| de alfabetização de 1984, no mesmo ano | 0,085 | 0,081 |
| de alfabetização de 1964 (as mães de 1984) | 0,116 | 0,114 |
| de escolaridade das **mulheres**, com o atraso da regra | – | 0,071 |

Quem mais pesa nessa queda é a África do Sul, com 10 %. Os dois casos que deram origem à pergunta
(Argentina 0,12 e Espanha 0,11) estão dentro do que a regra faz em toda parte.

Por onde passa a queda desses 45 (conta sobre a curva do jogo, trocando um termo por vez):

| Caminho | Filhos por mulher | Parte |
|---|---:|---:|
| escolaridade das mães, direto | −0,43 | 71 % |
| contracepção, que alcança quem foi à escola | −0,14 | 23 % |
| sobrevivência das crianças | −0,09 | 14 % |
| conforto e trabalho fora do campo (a renda) | +0,01 | −1 % |
| resto (médias de estados, fome de terra) | +0,04 | −7 % |
| **total** | **−0,61** | 100 % |

A mortalidade infantil e a renda explicam pouco: o efeito é direto.

### Nas fontes

| Fonte | O que mede | Filhos a menos por ponto |
|---|---|---:|
| Drèze e Murthi, distritos da Índia, 1981–91, tab. 3 | alfabetização feminina 15+, com efeito fixo de distrito, sem descontar a mortalidade infantil | 0,022 |
| Os mesmos, tab. 5 | descontando a mortalidade infantil | 0,020 |
| Mohanty e outros (2016), 1991–2011, tab. 4, modelo 1 | mudança da alfabetização feminina, descontando mortalidade até 5 anos e pobreza | 0,021 |
| Os mesmos, modelo 3 | também com os níveis de partida | 0,029–0,030 |
| Bongaarts (2010), 30 países da África subsaariana | mulher sem escola 6,3 filhos; com secundário ou mais, 3,4 | ≤ 0,029 |
| DHS, *Comparative Reports* 3 | a mesma diferença: 3,1 filhos na média da América Latina e Caribe; 1,0 a 3,2 na África subsaariana; 0,2 a 2,3 na Ásia | ≤ 0,031 (média da América Latina) |

As duas últimas linhas são teto, por conta deste estudo: levar 100 % das mulheres de nenhuma escola
ao **secundário** é muito mais do que alfabetizar, e a diferença entre grupos inclui renda e lugar.

A linha comparável do jogo é a das mulheres: **0,071 contra 0,020 a 0,030**, de 2,4 a 3,6 vezes. O
0,07 lembrado de memória no pedido é a ordem de grandeza da **comparação entre países** (0,05 a 0,06
nos mesmos dados), que mistura a escola com tudo que anda junto com ela.

**O que falta à escola está no tempo.** Drèze e Murthi acham 0,5 filho a menos em dez anos em todos
os distritos, que nenhuma causa medida explica (0,35 descontando a mortalidade infantil); Mohanty e outros, 0,5 em vinte anos. O jogo não
tem esse termo. A difusão pela língua que já existe (peso 0,10) desconta a média do mundo: distribui
a queda entre os povos e não a adianta para todos.

### Limites

- As fontes com controle são da Índia. Um distrito também recebe o costume do vizinho, e o efeito da
  escola sobre o país inteiro pode ser maior do que 0,03. Não achei medida desse excedente.
- O jogo usa a alfabetização de 20 anos antes; as fontes, a do mesmo ano.
- Murtin (2013), só o resumo lido, aponta a escola primária como a causa mais firme da transição
  desde 1870, à frente de renda e mortalidade. Isso apoia a escola como causa principal no longo
  prazo, e é o argumento contra baixar demais o peso.
- Regressão com efeito fixo nos mesmos territórios e anos, 1950–2015 (605 observações), sem outra
  variável: 0,034 ± 0,007 no mundo e 0,054 ± 0,007 no jogo. Com expectativa de vida e renda, 0,020 ±
  0,009 no mundo; no jogo, 0,004 ± 0,009, porque lá a expectativa de vida anda junto com a escola e
  a regressão não separa as duas. Por isso o efeito do jogo sai dos pares de rodadas.

## 3. O que isso custa hoje

Com `schools_on_account`, o mundo de 1984 tem **64,5 milhões de pessoas a menos** (1,2 %; entre 1,15 %
e 1,37 % nas 5 sementes). A mediana dos países é −0,2 %. Quem mais pesa é o México, −7,6 milhões
(−11 %); no Peru são −22 %, na Colômbia −16 %, em Portugal −14 %. Se a escola pesasse como nas
fontes, a perda seria perto de um terço disso (conta, não medida).

## 4. Decisão

| | O que faz | A favor | Contra |
|---|---|---|---|
| **NE1-A** | Deixa como está e anota | O total do mundo fecha; nada a recalibrar | A África segue caindo cedo, e toda regra que abre escola continua tirando gente demais |
| **NE1-B** (recomendada) | Passa parte do peso da escola para um termo de **difusão da transição**: a queda se espalha conforme mais povos já passaram por ela. Chave própria, desligada | Segue as fontes nos dois lados: escola em 0,02 a 0,03 e a queda comum no tempo. Sai do estado do mundo, sem data escrita no código | Recalibra a natalidade; pede rodadas de 100 anos com várias sementes |
| **NE1-C** | Só baixa o peso da escola | Uma constante | Quebra o total, que hoje fecha: o mundo ficaria com filhos demais |

Se for a B:

- O peso da escola iria de 0,57 para perto de **0,2** (conta: 0,57 × 0,020 a 0,030 ÷ 0,071 dá 0,16 a
  0,24, supondo que os outros caminhos encolham junto). A faixa vem das fontes, não do placar.
- Medir com a chave ligada e desligada: o efeito da escola nos mesmos pares, o total e a mediana por
  grupo das tabelas acima e a população do mundo.
- China e outras políticas de natalidade continuam dependência política, não meta.
- **Risco a olhar primeiro:** a difusão pode adiantar ainda mais a África, onde o jogo já cai cedo.
  O termo só serve se o atraso de quem está longe da fronteira da transição for grande o bastante.
- **Tela:** o termo entra na decomposição que a tela de População já mostra ("por que nascem tantos
  aqui"), como mais uma linha.

O começo tardio da queda na URSS (6,1 filhos em 1950 contra 3,1), na Romênia e na Espanha é outro
problema, de ponto de partida, e a NE1 não o resolve.

## 5. A regra: `fertility_custom` (desligada; ligada no perfil rd1)

O dono escolheu a NE1-B em 2026-12-23. Cada estado guarda um **costume da família pequena**, de 0 a 1
(`GameWorld::family_custom`, versão 97 do save).

- **Começo.** No primeiro mês ele é igual à escolaridade das mães daquele estado. Assim os
  nascimentos de 1925 são os mesmos com e sem a regra: o que separa os países em 1925 já está nos
  dados, e a regra só muda o que acontece depois.
- **Subida.** Todo mês ele fecha 1/360 da distância até o quanto os povos das suas famílias de línguas
  já andaram da família grande para a pequena, no mundo todo, contando o próprio estado: 0 com 6,5
  filhos por mulher, 1 com 1,75. Não desce.
- **Peso.** A escola fica com 0,20 e o costume com 0,37. Juntos são os 0,57 de hoje. Entre as classes de
  um mesmo estado nada muda.
- **Contracepção.** Ela chega às mães pela escola ou pelo hospital, o que alcançar mais. Com a regra, a
  parte da escola se reparte como o peso: 0,20/0,57 pela escola e 0,37/0,57 pelo costume. Uma
  mulher sem escola usa o que as vizinhas usam. O hospital continua como estava.
- A difusão pela língua que já existia (0,10, descontada a média do mundo) continua igual.

**De onde saem os números.** O 0,20 é o meio da faixa da seção 4 (0,16 a 0,24). O prazo é de uma geração;
numa conta sobre uma rodada guardada de cem anos, ele dá à Índia dos anos 80 uma queda de 0,30 filho
por década além de escola e mortalidade, contra 0,35 em Drèze e Murthi. Com 20 anos daria 0,45, com 40,
0,22. Nenhum dos dois foi ajustado ao total do mundo.

**Na tela.** A lista "por que nascem tantos aqui" da tela de População ganha a linha "Costume da família
pequena", com valor, peso e contribuição, e a linha da escola passa a mostrar o peso 0,20.

### Primeira medida, sem repartir a contracepção

> **Base antiga, não comparar linha a linha** com a medida seguinte: perfil `rd1` sem `depot_ammunition`.

60 anos × 5 pares; 101 anos × 3 pares para 2000 em diante e para a África. O critério foi escrito antes de rodar.

| Critério | Pedido | Medido | |
|---|---|---|---|
| Desligada; primeiro mês com ela ligada | igual | igual | passa |
| Efeito da escola em 1984, filhos a menos por ponto de escolaridade das mães | 0,016 a 0,034 | total 0,047, mediana 0,046 (sem a regra 0,074 e 0,067); quem mais pesa é o México, 11 % | **falha** |
| África, filhos por mulher | mais em 1984 e nunca menos até 2025 | 1984: 4,48 → 5,19 (real 6,12); de 2013–16 em diante, até 0,09 a menos | **falha** |
| Mundo sem a China | a menos de 0,4 do real, ou não mais longe que sem a regra | 1950: 5,16 → 5,20; 1984: 3,53 → 3,80; 2015: 2,03 → 2,05 | **1950 falha por 0,04** |
| População do mundo em 1975 | até 3 % | +1,8 %; mediana +0,3 %; quem mais pesa é a URSS, +7,3 % | passa |

- `schools_on_account` tira 1,08 % da população do mundo de 1984 sem a regra (mediana −0,09 %; México −9,6 %) e
  0,38 % com ela (mediana −0,05 %; México −5,1 %).
- Em 2025 o mundo tem 8,8 % mais gente com a regra (mediana 6,3 %; quem mais pesa é a China, +103 milhões).
- **Por que o efeito da escola falhou.** Conta sobre a curva do jogo, trocando um termo por vez: 0,023 vêm direto da
  escola, 0,021 da contracepção que ela ajuda a alcançar, 0,013 da sobrevivência das crianças, e os outros termos
  descontam 0,010. A seção 4 supunha que os outros caminhos encolheriam junto com o peso, e eles não encolheram. Daí a
  contracepção repartida acima.

**Os reais do critério foram corrigidos em 2026-12-23, depois desta medida.** O texto pedia "sem a China" e trazia os números
com ela.

| Filhos por mulher, real | 1950 | 1984 | 2015 |
|---|---:|---:|---:|
| Com a China (como estava escrito) | 4,95 | 3,66 | 2,52 |
| Sem a China (o que vale) | 4,70 | 3,95 | 2,71 |

### Segunda medida, com a contracepção repartida (a versão que ficou)

**Reprova em três dos cinco itens, por pouco em dois deles. O dono decidiu em 2026-12-23 ligá-la no perfil `rd1` junto com
`schools_on_account`, sabendo das três falhas; isso é um PR à parte, e aqui a chave entra desligada.** Perfil `rd1` com `depot_ammunition`, 60 anos × 5 pares e 101 anos × 3 pares, mesmo critério. Não haverá terceira
versão: isso foi combinado antes de rodar.

| Critério | Pedido | Medido | |
|---|---|---|---|
| 1. Desligada; primeiro mês com ela ligada | igual | igual | passa |
| 2. Efeito da escola em 1984, filhos a menos por ponto | 0,016 a 0,034 | total 0,040, mediana 0,036 (sem a regra 0,074 e 0,067); quem mais pesa é o México, 13 % | **falha** |
| 3. África, filhos por mulher | mais em 1984 e nunca menos até 2025 | 1984: 4,49 → 5,28 (real 6,12); de 2016–17 em diante, até 0,11 a menos | **falha** |
| 4. Mundo sem a China | a menos de 0,4 do real, ou não mais longe que sem a regra | 1950: 5,16 → 5,20 (real 4,70); 1984: 3,53 → 3,86 (3,95); 2015: 2,01 → 2,08 (2,71) | **1950 falha por 0,04** |
| 5. População do mundo em 1975 | até 3 % | +1,9 %; mediana +0,25 %; quem mais pesa é a URSS, +32 milhões, +7,8 % | passa |

População de 2025, nos mesmos territórios (relato, não meta; a política de filho único da China não está no jogo):

| Bilhões | Real | Sem a regra | Com a regra |
|---|---:|---:|---:|
| Com a China | 8,23 | 7,84 (−4,8 %) | 8,69 (+5,5 %) |
| Sem a China | 6,81 | 5,81 (−14,7 %) | 6,52 (−4,3 %) |

- **Longo prazo.** O combinado era dizer que a regra o piora se, sem a China, o jogo passasse do real em mais de 6 % e
  ficasse mais longe dele que sem a regra. Não aconteceu: ficou mais perto. Com a China, passa de 4,8 %
  abaixo do real para 5,5 % acima; a China sozinha tem 144 milhões de pessoas a mais que sem a regra.
- **Com a regra contra sem ela em 2025:** +10,8 % de gente (mediana +8,1 %; quem mais pesa é a China, +144 milhões,
  +7,1 %; a URSS tem +17,2 %).
- **`schools_on_account`** tira 1,08 % da população do mundo de 1984 sem a regra (mediana −0,11 %; México −9,6 %) e 0,29 %
  com ela (mediana −0,01 %; México −4,5 %).
- **O que sobra no item 2**, pela mesma conta: 0,023 da escola, 0,012 da contracepção, 0,013 da sobrevivência das
  crianças, e os outros termos descontam 0,006.

| Previsão, escrita antes de rodar | Medido | |
|---|---|---|
| Item 2 perto de 0,033 | total 0,040, mediana 0,036 | errou para baixo, 0,007 no total |
| África de 1984 acima dos 5,19 da primeira | 5,28 | acertou |
| População de 2025 acima da primeira (8,53 bilhões, mesmos territórios) | 8,69 | acertou |

**Um termo a estudar depois, fora desta regra.** O mundo pobre do jogo vive mais que o da história quase sem hospital, e isso
também sustenta população. A suspeita é `MEDICINE_REACH`, os 55 % do remédio moderno que chegam sem hospital nem escola,
sobre um nível (`H_MODERN`, 0,70) que não depende da renda. Num país pobre de 1984 com 35 % das mães na escola, isso dá
perto de 20 anos de vida. *Conta, não medida.*

## 6. O começo: `fertility_start_1925` (NT1, desligada)

A regra lê a escola das mães e erra o ponto de partida nos dois sentidos. Numa rodada do rd1, em 1925, o
Japão tem 2,55 filhos por mulher (real 5,22), a Holanda 2,28 (3,26), os Estados Unidos 2,37 (3,01), Portugal
6,49 (4,24), a Grécia 6,40 (3,52) e a Espanha 5,92 (3,82).

**O que é dado.** Os filhos por mulher de 1925 de 34 países (`data/scenario/1925/fertility.ron`): os que já
estavam na queda, abaixo de 5,85, e têm o número de estatística, não de estimativa do autor. O primeiro mês
lê esse número, e mais nada depois dele.

**O que é regra.** No primeiro mês, cada um desses países recebe o costume da família pequena que dá os
filhos de 1925. O que se soma ao costume é igual em toda a metrópole, e por isso os estados guardam as
suas diferenças; as colônias não mudam. Daí em diante o costume sobe como na seção 5, e o resto da queda
vem da sobrevivência das crianças, da escola, do conforto, da contracepção e da terra. Alguns países partem
de um costume acima de 1 (Portugal, Romênia, Grécia): famílias menores do que a escola explica. A parte que
ensina contracepção continua limitada a 1.

**O piso.** Antes da pílula, a fórmula não desce de 2,25 filhos por mulher (1,75 mais 0,5). O Reino Unido (2,2) e a
Alemanha (2,21) ficam abaixo disso em 1925, e por isso partem de 2,25: um erro de 0,05 e de 0,04. O piso não foi mexido.

**A difusão no primeiro mês.** A difusão entre as famílias de línguas é lida dos nascimentos do mês anterior, e em
janeiro de 1925 não há mês anterior. Sem cuidado, o costume seria resolvido sem ela e fevereiro a traria inteira: o
Japão cairia de 5,2 para 4,4 filhos em um mês (medido). Com esta chave, a partida resolve o costume duas vezes: a
primeira dá os nascimentos de onde se lê a difusão, a segunda já conta com ela. Por isso os outros países também
têm a difusão em janeiro. Com a chave desligada, janeiro continua sem difusão, como sempre foi.

**Quem fica na regra.** Os outros todos. China, Brasil, Turquia, Etiópia, Iugoslávia, Sião, Pérsia, África do Sul e
Colômbia só têm estimativa. Danzig, Sarre e Terra Nova teriam o número da Polônia, da Alemanha e do Canadá
de hoje. A União Soviética ainda não caía, e a queda que falta a ela depois (6,15 filhos em 1950 contra 3,07) não
se conserta com o ponto de partida.

**Conta de papel, não medida** (44 países com estatística; erro absoluto em filhos por mulher, média e mediana):

| | 1925 | 1935 | 1950 | 1965 |
|---|---|---|---|---|
| Sem a regra | 0,77 / 0,54 | 0,94 / 0,52 | 0,97 / 0,65 | 0,83 / 0,52 |
| Com os 34 | 0,13 / 0,00 | 0,61 / 0,50 | 0,59 / 0,30 | 0,74 / 0,49 |

**Critério, escrito antes da medida** (perfil rd1, 101 anos, 4 pares):

1. Desligada, nada muda em 10 nem em 101 anos.
2. 1925: erro médio dos 34 até 0,05.
3. 1950: o erro médio dos 44 cai ao menos 25 % e a mediana não sobe, nos 4 pares.
4. 1965: o erro médio dos 44 não sobe mais de 5 %.
5. Fora dos 34, os filhos por mulher de 1950 não mudam mais de 0,1 na mediana.
6. A população do mundo de 1950 não fica mais longe da real. A de 2025 e o PIB só se relatam.

**Medido** (2026-12-24, os quatro pares, sobre a simulação do main `2e62f1dd`):

| | Sem a regra | Com os 34 | Critério |
|---|---|---|---|
| 1. Desligada, 10 e 101 anos | | nada muda | passa |
| 2. Erro médio dos 34 em 1925 | | 0,03 | passa |
| 3. Erro médio dos 44 em 1950 | 0,96 | 0,60 | passa (−37 %) |
| 4. Erro médio dos 44 em 1965 | 0,85 | 0,75 | passa (−12 %) |
| 5. Mudança fora dos 34 em 1950 | | 0,005 | passa |
| 6. População do mundo em 1950, milhões (real 2.492) | 2.862 | 2.872 | **não passa** (0,3 % mais longe) |

O mundo do jogo já passa do real em 370 milhões sem a regra. Com ela o Japão sozinho ganha 35 milhões em 1950 e fica
em 102 milhões (real 86). A distância abre cedo: 75 milhões em 1935, contra 69. Os filhos por mulher pouco explicam
(4,8 em 1935, real 4,6; 4,0 em 1950, real 3,6). No jogo o japonês vive mais: 53 anos em 1925 e em 1935, contra 42 em
1920 e 48 em 1935 na história, e nada no jogo repete os 31 anos de 1945. Quanto cabe a cada causa não foi medido.

Em 2025 a população do mundo cai 1,4 % e o PIB por pessoa sobe 2,1 %; o PIB, +0,7 %, não passa do acaso. A chave
fica desligada.

**Na tela.** Nada novo: a linha "Costume da família pequena" mostra o costume com que o país começou.

## 7. O nível antes da queda (`fertility_before_fall`, desligada)

**O problema.** A regra dá 6,5 filhos por mulher a todo país cuja natalidade ainda não caiu. Na China e na Índia os
estudos do período dão menos: 5,5 e 5,8. Em 1950 o jogo tem 702 milhões de chineses (real 544) e 504 milhões de
indianos (real 441).

**A regra.** Os estados que a China e a Índia (Birmânia incluída) tinham em 1925 partem do nível delas. O número fica
com o estado, e não com quem o governa depois. As causas da queda, o piso e o freio da terra não mudam. As duas contas
que comparam um povo com o nível antes da queda usam o nível do próprio estado: a que diz se ele já está na transição
(um décimo abaixo do nível) e a que mede quanto da queda ele já fez. Sem isso a China pareceria adiantada e puxaria os
vizinhos.

**Por que só as duas.** São as que têm fonte e pesam no mundo. Uma regra geral, em que o nível subiria com a saúde, foi
testada nos dados da ONU e não se sustentou. Os 6,5 de partida da União Soviética não são o problema dela.

**Fontes.** Dois números isolados, citados em `data/scenario/1925/SOURCES.md`. O da China é contestado (5,78 e 6,38 em
outros estudos).

**Critério, escrito antes da medida** (perfil rd1, 101 anos, 4 pares, em dois casos: os dois países, e só a China):

1. Desligada, nada muda em 10 nem em 101 anos.
2. Janeiro de 1925: China 5,50 ± 0,05 e Índia 5,80 ± 0,05; nenhum outro país muda.
3. População de 1950: cada país tratado fica mais perto da real, nos 4 pares.
4. População de 1984 e de 2023: em cada país tratado e no mundo, o erro não cresce mais de 3 pontos (mediana).
5. Filhos por mulher de 1950: o erro contra a ONU não passa de 0,5.
6. Países não tratados com mais de 10 milhões: a população de 1950 muda no máximo 1 % (mediana).

**Previsão, de papel.** A China melhora em 1950 (623 milhões), 1984 (999, real 1.044) e 2023 (1.530, real 1.423), e
reprova por pouco no item 5 (5,18 filhos contra 5,81). A Índia melhora em 1950 (466) e reprova no item 4: 842 milhões em
1984 (real 984) e 1.367 em 2023 (real 1.911).

**Medido** (2026-12-24, os quatro pares, sobre a simulação do main `23580c57`):

| | Os dois países | Só a China |
|---|---|---|
| 1. Desligada, 10 e 101 anos | nada muda: passa | (a mesma chave) |
| 2. Janeiro de 1925 | China 5,50, Índia 5,80, fora delas nada: passa | China 5,50: passa |
| 3. População de 1950 | China e Índia mais perto: passa | mais perto: passa |
| 4. Erro da população, 1984 e 2023, em pontos | China −22,6 e −28,3, mundo −8,7 e −2,4; Índia +10,7 e +13,2: **não passa** | China −22,6 e −29,5, mundo −5,5 e −5,9: passa |
| 5. Erro dos filhos por mulher de 1950 | China 0,55: **não passa**; Índia 0,27 | China 0,54: **não passa** |
| 6. Maior mudança em país não tratado, 1950 | Argentina, −1,15 %: **não passa** | Argentina, −0,9 %: passa |

População em milhões, média dos pares:

| | 1950 | 1984 | 2025 |
|---|---|---|---|
| China: real | 544 | 1.044 | 1.416 |
| China: sem a regra → com os dois → só a China | 702 → 615 → 615 | 1.285 → 1.048 → 1.050 | 2.171 → 1.747 → 1.740 |
| Índia: real | 441 | 984 | 1.950 |
| Índia: sem a regra → com os dois → só a China | 504 → 460 → 504 | 997 → 867 → 998 | 1.707 → 1.448 → 1.703 |
| Mundo: real | 2.492 | 4.780 | 8.229 |
| Mundo: sem a regra → com os dois → só a China | 2.863 → 2.728 → 2.773 | 5.323 → 4.908 → 5.058 | 8.715 → 7.867 → 8.152 |

Índia inclui Paquistão, Bangladesh e Birmânia. O real de 2025 é projeção. O PIB mundial de 2025 cai de 0,6 a 1,6 % com os
dois países e de 0,2 a 1,3 % só com a China.

Nenhum dos dois casos passa em tudo. Só com a China falta um item, por 0,04 filho: em 1950 ela tem 5,27 filhos por mulher
(ONU 5,81), e sem a regra tinha 5,83. A chave fica desligada.

## Fontes

- Drèze, J.; Murthi, M. *Fertility, Education and Development: Further Evidence from India*. LSE.
  <http://eprints.lse.ac.uk/6663/1/Fertility,_Education_and_Development.pdf>
- Mohanty, S. K. e outros (2016). "Distal determinants of fertility decline: Evidence from 640 Indian
  districts". *Demographic Research* 34, art. 13.
  <https://www.demographic-research.org/volumes/vol34/13/34-13.pdf>
- Bongaarts, J. (2010). "The causes of educational differences in fertility in Sub-Saharan Africa".
  *Vienna Yearbook of Population Research* 8: 31–50. <https://hw.oeaw.ac.at/0xc1aa5576%200x0024fc3f.pdf>
- MEASURE DHS+, *Comparative Reports* 3, ORC Macro. <https://dhsprogram.com/pubs/pdf/CR3/cr3.pdf>
- Murtin, F. (2013). "Long-Term Determinants of the Demographic Transition, 1870–2000". *Review of
  Economics and Statistics* 95(2): 617–631 (só o resumo).
  <https://ideas.repec.org/a/tpr/restat/v95y2013i2p617-631.html>

- Gapminder, *Total fertility rate*, versão 15 (2024), CC BY 4.0. <https://gapm.io/dtfr>. É o dado da seção 6; o crédito e quem
  confere cada número estão em `data/scenario/1925/SOURCES.md`.

Fora os da Gapminder, os números destas fontes são só citados; nenhum entrou em `data/`.
