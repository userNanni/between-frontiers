# Gente por terra: por que o país pobre não vira a chave (estudo, 2026-12-23)

Pergunta: por que a Índia e a China trocam o braço pelo trator tão cedo quanto os EUA, e por que já em 1925
há tanta gente na roça própria? Nenhuma regra nem dado mudou.

**Resposta curta.** O jogo tem a gente e a terra certas em cada país, mas toda fazenda à mão tem os mesmos 975
postos em 50 km², da Argentina ao Japão. Quem não cabe vai para a roça própria, que não disputa salário com a
fazenda, então o salário do campo não cai onde sobra gente. E a produtividade alta dos EUA entra como colheita
maior por km², quando na fonte ela é mais terra por braço.

Cada número traz a origem: **fonte**, **medido** (rodada `rd1` de estudo, janeiro de 1925, uma repetição, sem
código novo) ou **conta** (cálculo deste estudo sobre os outros dois).

## 1. O dado

Braços ativos no campo por km² de lavoura. A coluna da fonte também é *conta*: nenhuma fonte aberta que lemos
publica a divisão pronta. No jogo, braço é 0,4 da gente camponesa, diarista e dona de terra; a lavoura é a do
`land.ron`.

| | fonte | faixa | jogo, toda a lavoura | jogo, num nível de grão à mão |
|---|---:|---:|---:|---:|
| Japão | 243 | 220–243 | 214 (com Coreia e Taiwan) | 19,5 |
| Egito | 193 | 180–193 | 231 | 19,5 |
| China | 163 | 163–200 | 136 | 19,5 |
| Índia britânica | 64 | 62–85 | 57 | 19,5 |
| Brasil | 60 | 50–60 | 187 | 19,5 |
| Alemanha | 50 | 48–50 | 33 | 19,5 |
| França | 36 | 33–39 | não separa as colônias | 19,5 |
| EUA | 8,3 | 6,7–8,3 | 8,8 | 19,5 |
| Argentina | 6,4 | frágil | 6,5 | 19,5 |

- **A gente e a terra estão perto da fonte** em sete dos oito países que dá para comparar (a Alemanha fica um
  terço abaixo). A exceção é o Brasil: o `land.ron` tem 41 mil km² de lavoura, e o censo brasileiro de 1920 tem 66 mil (188 mil em 1940).
- **O nível é que não acompanha.** Ele emprega o dobro da fonte nos EUA e um oitavo dela na China. No arroz
  o nível tem 25 km² e emprega 39 por km².
- A fonte conta floresta e pesca junto e registra a mulher da família de modo muito diferente em cada país. Os
  anos também variam (de 1930 a 1947). Serve para a ordem de grandeza, não para acertar a segunda casa.

### Faltam fazendas nos EUA

| | níveis à mão | valor por nível, a preço-base (Índia = 1) | níveis de grão, milho, arroz e beterraba | terra desses níveis, no máximo | trigo + milho + arroz em 1925, fonte |
|---|---:|---:|---:|---:|---:|
| EUA | 4.555 | 4,4 | 1.585 | 79 mil km² | 626 mil km² |
| Índia britânica | 14.606 | 1,0 | 5.533 | 277 mil km² | 458 mil km², sem o milho |

Os EUA usam 4 % da sua lavoura com essas quatro fazendas (*conta*: 50 km² por nível). A montagem de 1925 calcula
uma produtividade por país e a multiplica pela colheita do nível; com colheita maior, bastam menos níveis.
A colheita por hectare da época não era essa:

| Quintais por hectare, média 1920–24, fonte | trigo | milho | arroz |
|---|---:|---:|---:|
| EUA | 9,9 | 17,8 | 19,8 |
| Índia | 7,9 | 8,8 | 14,7 |
| Japão | 12,5 | 16,4 | 33,9 |
| Egito | 17,0 | 21,7 | 28,4 |
| Alemanha | 16,7 | – | – |
| França | 13,8 | 10,5 | – |
| Argentina | 8,2 | 16,0 | – |
| Brasil | 12,6 | 16,7 | 19,1 |

No trigo, o hectare americano rendia 1,25 vez o indiano, e não 4,4. A comparação de 4,4 mistura todas as
fazendas à mão, com misturas de cultura diferentes; a distância é grande demais para vir só disso.

Os números foram conferidos na imagem das páginas 38, 39 e 46 a 49 do *International Statistical Year-Book 1926*, da
Liga das Nações (Genebra, 1927), com dados do Instituto Internacional de Agricultura. No trigo do
Japão, o anuário publica 12,5, mas a produção dividida pela área da mesma tabela (7.260 ÷ 497) dá 14,6; a tabela
acima usa o publicado. A China não aparece nessas páginas.

## 2. O mecanismo

**Por que há tanta roça própria já em 1925.** São duas contas, uma em cada ponta:

| | braços no campo (milhões) | postos em fazenda (milhões) | postos por braço | reserva que a regra faz |
|---|---:|---:|---:|---:|
| EUA | 16,0 | 4,1 | 26 % | 10 % |
| Alemanha | 6,8 | 2,1 | 31 % | 10 % |
| Argentina | 1,1 | 0,5 | 48 % | 10 % |
| Japão | 15,2 | 3,3 | 22 % | 43 % |
| Egito | 3,3 | 0,45 | 14 % | 73 % |
| Brasil | 7,7 | 1,15 | 15 % | 78 % |
| Índia britânica | 91,6 | 13,9 | 15 % | 80 % |
| China | 135,5 | 16,4 | 12 % | 80 % |

1. **País pobre: a regra reserva.** `econ/setup.rs` põe em fazenda uma parte da gente do campo igual à renda por
   pessoa dividida por 6.000, entre 20 % e 90 %. O resto vai para a roça própria. É valor de desenho, sem fonte.
2. **País rico: falta posto.** A reserva é de 10 %, mas as poucas fazendas, de colheita alta, não ocupam os
   outros 90 %. Toda sobra de gente do estado entra como camponês, inclusive a que não é do campo.

**Por que o salário do campo não cai sozinho.**

- **A gente por nível é fixa** (`methods.jobs`). Mais braços no estado não entram na fazenda nem baixam o que ela
  paga.
- **A sobra sai do mercado.** Quem não tem posto planta para comer (`week::subsistence_food`) e não aparece na
  conta de salário nenhuma.
- **O salário que decide o método é um só por país** (`monthly::wages_and_hands`): a média de quem tem emprego,
  cidade incluída.

| Por braço e por semana, julho de 1926 (medido) | campo pago | cidade | média | campo ÷ média |
|---|---:|---:|---:|---:|
| EUA | 184,7 | 421,1 | 366,4 | 0,50 |
| Japão | 83,8 | 142,1 | 123,7 | 0,68 |
| Índia britânica | 50,0 | 80,5 | 68,4 | 0,73 |
| China | 45,9 | 78,0 | 65,8 | 0,70 |

Dentro da fazenda a Índia paga 50 por semana; na roça própria, com a comida contada, a mesma pessoa tem 9
(*conta*). Nada liga os dois valores.

**O que a literatura diz.**

- Lewis (1954): onde sobram braços, o piso do salário é o que o lavrador médio colhe, e o emprego fora paga
  30 % ou mais acima disso. No jogo a fazenda indiana paga mais de cinco vezes.
- Dobrar os braços na mesma terra não dobra a colheita. A elasticidade fica perto de 0,4 em 38 países em 1960
  (Hayami e Ruttan, 1969) e no Japão de 1930–35 (Akino e Hayami, 1973). *Conta*: 32 % a mais por hectare e 34 % a
  menos por braço.
- Boserup (1965): mais gente leva a cultivo mais intenso. Não achamos texto aberto, então não tiramos número.
- Se havia braço totalmente ocioso é disputado. Sobre a gripe de 1918 na Índia, Donaldson e Keniston não veem o
  salário rural mudar, e Fenske e outros veem subir. Por isso nenhum degrau supõe braço de produto zero.
- **A elasticidade serve para a mudança, não para o ponto de partida.** Sozinha, ela daria aos EUA metade da
  colheita por hectare da Índia, quando a fonte dá 1,25 vez. O nível de 1925 tem de vir da tabela de colheitas.

## 3. Degraus, do menor ao maior

Cada um em chave própria, desligada e neutra. Vale para qualquer país, sem fator por país.

| Degrau | O que faz | Mapa de 1925 | O que o jogador vê |
|---|---|---|---|
| **GT0** (escrito, sem medida) `new_level_family_hours`, `tractor_hands_by_source` | o nível novo escolhe o método com a mesma conta da troca; o trator dispensa 24 % dos braços, como na fonte | não muda | na obra, o método escolhido e as horas da família que pesaram |
| **GT1** salário do campo | a escolha do método na fazenda usa o que o campo paga, média móvel de 12 meses, em vez da média do país | não muda | salário do campo ao lado do da cidade, por estado |
| **GT2** fazenda de 1925 pela terra | a colheita por nível vem da tabela da época; os postos por nível vêm dos braços e da lavoura do estado; a família come da própria colheita e vende o resto | muda, tabela abaixo | braços por km², colheita por hectare, terra em uso e terra livre |
| **GT3** gente que entra e sai | a cada mês uma parte pequena da sobra entra na fazenda, ou sai para a cidade; a colheita cresce com 0,4 e o ganho por braço cai | igual ao GT2 | a pressão sobre a terra subindo ou caindo, e o salário que ela puxa |
| **GT4** roça própria é o que sobra | acaba a reserva por renda; roça própria só onde há terra livre | igual ao GT2 | três grupos separados: na fazenda, na roça própria, sem terra |

- **GT1 sozinho não resolve.** O campo já paga relativamente menos nos EUA (0,50) que na Índia (0,73). Com um
  salário do campo de 0,3 imposto por igual, a sonda anterior pôs a troca americana antes da indiana, mas com
  poucos tratores (68 mil em 1935, contra cerca de 1 milhão na vida real). Vale medir, não ligar só.
- **GT2 é o degrau que conserta a causa e o mais caro.** Colheita e postos têm de mudar juntos: só a colheita
  exigiria mais braços do que os EUA têm (*conta*: 26 mil níveis de 975 postos são 25 milhões). A parte difícil é
  a comida: hoje a da roça própria fica fora da fazenda, e contá-la duas vezes inflaria a colheita do mundo.
- **GT3 precisa de ritmo com fonte.** Não temos; é a primeira busca, se o degrau for aprovado.

### O que o GT2 mudaria no mapa (tudo conta, nada medido)

Conta com a gente e a lavoura que o jogo já tem e toda a lavoura em fazenda de 50 km². É o caso extremo.

| | postos por nível: hoje → GT2 | camponeses sem fazenda: hoje → GT2 | ganho do braço por semana: hoje → GT2 |
|---|---:|---:|---:|
| EUA | 975 → 440 | 78 % → perto de 0 | 185 → cerca de 115 |
| Índia britânica | 975 → 2.850 | 87 % → perto de 0 | 50 → cerca de 17 |
| China | 975 → 6.800 | 90 % → perto de 0 | 46 → cerca de 7 |

- **População por ofício:** o total de camponeses não muda; muda quem tem fazenda.
- **Produção:** a meta é o mesmo total de 1925. Os EUA passam a ter várias vezes mais níveis, cada um com
  colheita menor; a Índia, mais gente em cada nível.
- **Renda:** a distância entre o braço americano e o indiano sobe de 3,7 para cerca de 7 vezes. A média do país
  fica quase igual, porque a renda alta de poucos se reparte entre todos. O valor da China fica igual ao da comida
  da roça própria de hoje (6,5): lá o nível precisa render mais, e a colheita chinesa ainda falta na tabela.
- **Preço da comida:** deve ficar perto do atual se a produção total ficar. É a primeira coisa a medir.
- **Trator:** por nível, a máquina disputa com 440 braços caros nos EUA e 2.850 baratos na Índia. Só o preço do braço
  não garante a ordem; a sonda mede.

### O salário do campo (GT1)

Chave `farm_wage_picks_method`, desligada (`econ::farm_pay`).

- **O que muda.** A fazenda pesa braço contra máquina com o que o campo paga, e não com a média do país, que conta a
  cidade. Vale para a fazenda que troca de método e para o nível novo.
- **O que é o salário do campo.** A renda da semana dos camponeses e trabalhadores rurais empregados, dividida por
  eles, no país inteiro. Fica de fora a sobra que o camponês sem fazenda vende: nenhuma fazenda a paga, e na Índia
  de 1955 ela seria um quarto da leitura (medido: 39 de 140 por braço). A leitura anda um doze avos por mês, para que uma safra não escolha a máquina de vinte anos.
- **País com menos de 10 mil braços no campo** lê a média do país, como antes.
- **O que não muda.** Nenhum salário, preço ou posto. Fábrica, mina e serviço seguem com a média do país.
- **Na tela do estado**, o salário do campo aparece ao lado do da cidade.
- **Save antigo** abre com a leitura vazia, e ela recomeça no mês seguinte.

**A medida.** 60 anos, 5 repetições com sementes pareadas, `rd1` do main `e64a57f4` com o trator pelas fontes (GT0:
`tractor_cost_by_source`, `tractor_harvest_by_source`, `tractor_hands_by_source`) nos dois lados. "Ano da troca" é o
primeiro janeiro em que menos da metade das fazendas de grão trabalha à mão. O critério foi escrito antes da rodada.

| País | ano da troca sem GT1 | ano da troca com GT1 | à mão em janeiro de 1932, sem → com |
|---|---|---|---:|
| EUA | 1931 nas cinco | 1932 nas cinco | 8 → 26 % |
| Índia | 1931 em quatro, 1932 em uma | 1932 em duas, 1933 em três | 27 → 58 % |
| China | 1931 nas cinco | 1931 em uma, 1932 em quatro | 14 → 30 % |

- **(a) Os EUA trocam antes da Índia e da China em pelo menos 4 de 5 repetições: não passa, 0 de 5.** A Índia passa
  a trocar depois dos EUA em três das cinco, mas a China troca no mesmo ano ou antes. E em 1940 não sobra fazenda à
  mão em nenhum dos três.
- **(b) O mundo de 1950 não piora com |t| > 2,8: passa.** PIB de +0,2 a +0,7 % (t = +4,2); população de −0,07 a
  +0,01 % (t = −2,3).
- **Sem o trator pelas fontes** (só informativo, mesma base e sementes): também 0 de 5. A Índia passa a trocar em 1933
  nas cinco, depois dos EUA (1932 nas cinco); a China troca em 1931 em três e em 1932 em duas.
- **Hipótese, não medida:** falta a GT2. Hoje a fazenda chinesa tem a mesma terra e a mesma gente que a americana, e
  só o salário as separa.
- **Próximo teste:** GT1 e GT2 juntas, com o mesmo critério (a) e (b), o mesmo trator e as mesmas sementes. Até lá a
  chave fica desligada.

### A fazenda de 1925 pela terra (GT2)

Chave `farm_by_land`, desligada (`econ::setup`, `econ::farm_land`). Muda o mapa de 1925 e só vale para partida nova.

- **Quem trabalha na terra tem fazenda.** Acaba a reserva por renda; sem fazenda fica só a folga que a montagem já
  deixa em todo ofício.
- **Quem sobra na cidade não é camponês.** A montagem punha todo desempregado como camponês. Com a chave, só a parte
  do campo no emprego do país (`workforce`) fica camponesa; o resto procura trabalho como operário. O que essa gente
  vende na rua entra na conta do PIB de 1925 (`setup::street_work`).
- **O nível tem sempre a mesma gente; o que varia é a terra.** A lavoura do estado (`land.ron`) é repartida entre as
  fazendas dele. É a mesma conta de fixar a terra e variar a gente, sem mexer em nenhum posto.
- **A colheita sai da divisão**, igual para todo país: a produção que a montagem calcula, dividida pela gente do campo
  (`workforce.csv`) e pela lavoura. A tabela de 1920–24 (`crop-yields.pt-BR.md`) não entra no jogo; serve de régua.
- **Dentro do país**, cada estado recebe fazendas na proporção da gente que mora fora das cidades, só com as culturas
  que a terra dele aceita.
- **Terra livre.** Em 1925 toda a lavoura está em uso. Fazenda nova depende de abrir pasto ou mata, e a roça própria
  também.
- **A família come da própria colheita e vende o resto** (`week::own_table`). Nas fazendas de comida que a família toca, ela
  separa até uma ração inteira por pessoa. A fazenda vende pelo menos o que paga as ferramentas dela.
- **O que fica em casa conta como produção e como renda.** Entra no PIB a preço de 1925, sem passar pelo mercado. Conta
  também no ganho do campo que a migração compara com o da cidade.
- **Simplificação.** Quem planta só algodão ou café compra a comida, como o operário. A família não guarda sobra de um ano
  para outro.
- **Save antigo** abre como estava, com a terra do catálogo em todo nível.

**PIB de 1925 contra o do cenário.** Diferença entre o que os países produzem no primeiro ano e o PIB que o cenário dá a
eles. Uma rodada de dois anos no `rd1`, a preços de 1925:

| | Sem a chave | Com a chave |
|---|---:|---:|
| 44 maiores países, soma | +0,6 % | +2,6 % |
| 44 maiores, desvio absoluto mediano por país | 3,4 % | 2,7 % |
| China | −4,2 % | +1,5 % |
| Índia | +0,4 % | +2,8 % |
| Estados Unidos | +3,3 % | +5,8 % |
| União Soviética | +11,1 % | +10,2 % |
| Canadá | +13,3 % | +16,2 % |
| Brasil | +3,2 % | +12,1 % |

**Dependência: o Brasil fica alto demais.** O excesso está na colheita. Pôr a lavoura do censo de 1920 em cada estado
(LB1, dado que não está no jogo) tira só cerca de um ponto dele. O resto não tem causa medida; Canadá e União
Soviética passam do cenário também sem a chave.

### A fazenda gasta que volta (GT5)

Duas chaves, desligadas, que podem ser ligadas juntas ou uma só. O dono escolheu as duas juntas em 2026-12-23.

- **O problema.** Todo nível privado perde 1,5 % ao ano, e cada tipo só abre um nível por mês em cada estado. Com a
  GT2 a China tem 150 mil níveis pequenos: perde perto de 1.800 por ano e quase não repõe.
- **A: repor (`farm_levels_put_back`, `econ::monthly::put_back`).** Só age onde a GT2 repartiu a terra. A
  cada mês a fazenda repõe até um doze avos dos níveis que faltam na terra já aberta. O dinheiro continua sendo o do
  fundo de obras, na ordem do retorno, e cada nível precisa de camponeses sem fazenda para tocá-lo.
- **B: não gastar (`hand_farms_last`, `econ::yearly::kept_by_family`).** O nível tocado à mão não se gasta: a família o
  mantém com o próprio trabalho. O nível com máquinas continua perdendo 1,5 % ao ano. Vale para lavoura, criação e pesca,
  com ou sem a GT2. O fundo também deixa de pagar o conserto do último nível à mão do país (EF1).
- **O que não muda.** A fazenda que dá prejuízo continua fechando. Abrir pasto ou mata segue em um nível por mês. O
  nível novo escolhe o método como antes.

**A triagem.** Dez anos do `rd1`, com a GT1 e a GT2 em todos os pacotes. As três sementes deram linhas idênticas, então
vale como **uma rodada**. O critério foi escrito antes: a parte do campo nos empregos da Índia a até 5 pontos de 70,6 %
(censo de 1931) em janeiro de 1930 e de 1934; na China, os camponeses sem fazenda não crescem mais que os camponeses
adultos; e o PIB do mundo em janeiro de 1930 a até 5 % da base. **Os quatro pacotes reprovam.**

Parte do campo nos empregos, em janeiro de 1925, 1930 e 1934:

| | Sem as chaves | GT1 + GT2 | com A | com B | com A e B |
|---|---|---|---|---|---|
| Índia | 28,9 · 24,3 · 17,1 % | 74,8 · 66,1 · 57,2 % | 74,8 · 68,9 · 59,9 % | 74,8 · 69,3 · 60,2 % | 74,8 · 71,9 · 64,7 % |
| China | 26,5 · 22,6 · 17,4 % | 79,5 · 73,3 · 59,9 % | 79,5 · 76,5 · 67,8 % | 79,5 · 75,8 · 64,8 % | 79,5 · 78,2 · 70,6 % |

- **A conta da Índia foi corrigida depois de ver os números.** O critério pedia o campo sobre todos os empregos, mas a
  fórmula escrita ao lado contava o campo duas vezes. Os limites não mudaram, e o veredito também não:

| Índia, 1930 · 1934 | GT1 + GT2 | com A | com B | com A e B |
|---|---|---|---|---|
| Fórmula escrita (errada) | 39,8 · 36,4 % | 40,8 · 37,5 % | 40,9 · 37,6 % | 41,8 · 39,3 % |
| Fórmula certa | 66,1 · 57,2 % | 68,9 · 59,9 % | 69,3 · 60,2 % | 71,9 · 64,7 % |

- **1934 depende do trator (TR1).** Na Índia e na China as fazendas trocam a mão pela máquina no começo dos anos 30, e os
  braços sobram. Com A e B, a Índia ainda tem 81 mil níveis à mão em 1930 e 51 mil em 1934.
- **O PIB depende de onde nasce a demanda.** O PIB de 1929 do mundo passa 6,7 % da base com A e B, quase tudo em obras e
  manutenção. Com `fear_keeps_money` ligada nos dois lados a diferença cai para 2,4 %; na Alemanha vai de 16,1 para
  0,3 %, na França de 12,1 para 0,1 % e no Reino Unido de 7,2 para −1,5 %. Uma rodada por caso.

### O pomar de clima temperado

Chave `temperate_orchards`, desligada (`econ::setup`). Muda o mapa de 1925 e só vale para partida nova.

- **O que falta hoje.** A fruta só nasce em clima quente e até 42° de latitude. Alemanha, Polônia, Tchecoslováquia e
  Suécia não plantam nenhuma e compram fora toda a que comem.
- **A regra.** Clima oceânico e continental também aceita fruta, com aptidão baixa (`data/scenario/1925/orchards.ron`,
  método em `LAND.md`). Vale a maior entre ela e a de hoje: nenhum estado perde terra para fruta, e nenhuma outra
  fazenda muda de teto.
- **O bem continua um só (BN1, decidido pelo dono em 2026-12-24).** Maçã, laranja e banana são a mesma fruta. Quem
  planta a própria maçã deixa de comprar também a banana, e o comércio de banana, que existia em 1925, encolhe junto:
  Honduras, Costa Rica e Jamaica vendem pouca fruta. A perda é aceita. Um segundo bem, só de fruta tropical (BN2), não
  entra; fica anotado em `ui-refinement.pt-BR.md`, "Candidatos a simplificação".
- **Medido (`rd1`, 51 semanas de 1925, 4 pares de repetições, que diferem em até 0,01).** Milhões de
  toneladas de fruta por ano, sem a chave → com ela. O critério foi escrito antes das rodadas.

| | Sem → com | Critério | |
|---|---|---|---|
| Comércio mundial | 21,7 → 2,8 | até 5 | passa |
| Compra líquida: Alemanha | 5,0 → −0,8 | até 1 | passa |
| França · Reino Unido | 2,6 → 0,1 · 2,8 → 0,1 | até 1 | passa |
| Polônia · Tchecoslováquia | 1,9 → 0,0 · 1,1 → −0,1 | até 1 | passa |
| Produção: Índia · Brasil · Cuba | 19,5 → 12,5 · 1,31 → 1,10 · 0,36 → 0,27 | ao menos metade | passa |
| Produção: Honduras · Costa Rica | 0,21 → 0,05 (24 %) · 0,09 → 0,04 (41 %) | ao menos metade | **reprova** |
| Preço médio: Alemanha · França · Reino Unido | 1,12 → 1,00 · 1,05 → 1,01 · 1,05 → 1,01 | 0,95 a 1,10 | passa |
| Erro de grãos · milho · arroz contra a fonte | −1,0 % · −3,1 % · −0,4 % | não sobe mais de 5 % | passa |

- **A chave segue desligada: um item reprovou.** O comércio de fruta chega perto do de 1925 (as tabelas do USDA somam
  1,4, só com maçã, laranja e limão), mas Honduras fica com 24 % da produção (0,205 → 0,050) e Costa Rica com 41 %
  (0,094 → 0,039). **Perda aceita pelo dono na BN1 em 2026-12-24:** é o comércio de banana, uma dependência anotada, não
  uma meta. O critério não mudou. A Jamaica está no mercado britânico, e a produção dela não foi medida à parte.
- **Medido em 101 anos (`rd1`, 4 pares com o mesmo empurrão): passa.** A diferença de 2025 cabe no ruído. O limite sai do
  desvio entre 8 rodadas sem a chave.

| Mundo em 2025, com a chave menos sem | Os quatro pares | Limite de um par | Média | Limite da média |
|---|---|---|---|---|
| População, % | −0,3 · −0,2 · +0,3 · +0,5 | 1,1 | +0,1 | 0,6 |
| PIB, % | −0,8 · −0,7 · −0,8 · +0,4 | 1,8 | −0,5 | 0,9 |

- **Quem ganha e quem perde (fora do critério, olhado depois).** PIB, média dos 4 pares, em %; entre parênteses, o limite
  do ruído. Honduras e Costa Rica começam mais pobres e, em 2025, a diferença se perde no ruído. A Índia fica cerca de
  2 % abaixo até o fim. A Alemanha e a França ficam acima em 1960.
- **De onde vem a queda da Índia.** Em 1925 é a fruta: a produção de bens cai 4,3 bilhões de dólares, 4,1 deles em
  fruta, e o PIB cai 1,1 % (4 bilhões). Que ela chegue a 2 % em 1960 não está explicado: falta medir a renda da roça
  indiana por bem em 1960, sem e com a chave, porque o histórico guardado só traz oito bens e nenhum é a fruta.

| | 1930 | 1960 | 2025 |
|---|---|---|---|
| Honduras | −4,5 (0,7) | +10,9 (6,3) | +19,2 (33,4) |
| Costa Rica | −4,4 (0,9) | −4,3 (10,1) | −12,2 (65,4) |
| Índia | −0,6 (0,1) | −2,0 (0,8) | −2,1 (1,1) |
| Alemanha | +0,6 (0,3) | +4,4 (1,4) | +2,1 (2,2) |
| França | +0,4 (0,5) | +2,7 (1,4) | +0,7 (4,6) |

- **O consumo de casa não muda.** A Índia deixa de vender 6,8 milhões de toneladas e produz 7,0 a menos; os Estados
  Unidos, 4,9 e 4,8.

### O que impede ligar as três chaves

**`farm_by_land`, `farm_levels_put_back` e `hand_farms_last` não ligam no `rd1` antes de a IS1 estar medida**. A
IS1 é a regra que vai acertar a indústria e os serviços de 1925; foi aprovada em 2026-12-23 e ainda não existe no jogo. A montagem só lê do cenário a parte da agricultura (`econ::setup`). Com a
GT2 o campo chega ao censo, e a indústria fica com menos postos do que tinha.

Em 1º de janeiro de 1925, censo · sem as chaves · com GT1, GT2, A e B:

| | Campo, % dos ocupados | Indústria, % dos ocupados | Postos de indústria por posto de serviço |
|---|---|---|---|
| Itália | 55,7 · 17,5 · 58,9 | 29,1 · 34,2 · 15,2 | 1,90 · 0,71 · 0,59 |
| Alemanha | 30,5 · 10,9 · 31,4 | 41,4 · 36,3 · 24,2 | 1,47 · 0,69 · 0,55 |
| Polônia | 72,3 · 16,6 · 71,3 | 12,1 · 36,1 · 11,0 | 0,78 · 0,76 · 0,62 |

Em milhões de postos na indústria: Itália 5,35 · 4,29 · 2,17; Alemanha 13,24 · 7,11 · 5,56; Polônia sem total no censo
lido · 2,68 · 1,13. Os censos servem só de régua e não entram no jogo: Itália 1921 (*Annuario Statistico Italiano*
1927, p. 27, tab. 10), Alemanha 1925 (*Wirtschaft und Statistik* 1927, nº 10, p. 448) e Polônia 1921 (*Mały Rocznik
Statystyczny* 1930, tab. 19). O jogo conta transporte e construção na indústria; o número da Itália e o da Polônia
incluem transporte, o da Alemanha não.

**O dinheiro que os capitalistas não conseguem gastar.** Com menos fábricas há menos capitalistas, cada um mais rico. O
que passa do teto de gasto deles (`spare_ceiling`, `purchases.ron`) vai para o fundo de obras. Medido em 1925, uma rodada,
com `fear_keeps_money` nos dois lados; sem as chaves → com elas:

| | Entrada a mais no fundo, % do PIB | Acima do teto, % do PIB | Capitalistas, mil |
|---|---:|---:|---:|
| Itália | +8,5 | 0,1 → 7,6 | 468 → 236 |
| Polônia | +8,6 | 0,0 → 7,9 | 264 → 117 |
| Espanha | +4,8 | 0,0 → 4,9 | 220 → 134 |
| França | +4,0 | 1,9 → 5,4 | 773 → 536 |
| Alemanha | +3,4 | 0,9 → 4,6 | 796 → 585 |
| Japão | +1,4 | 0,0 → 0,9 | 724 → 496 |

### A fábrica e o serviço de 1925 pelo censo (IS1)

Chave `trades_by_census`, desligada (`econ::setup`, `econ::sectors`). Muda o mapa de 1925 e só vale para partida nova.

- **O problema.** A montagem acertava só a parte do campo. Quantos trabalham na fábrica e no serviço saía do que o país
  compra, com uma produtividade só para os dois.
- **A regra.** Cada país tem duas produtividades a mais, uma da indústria e uma dos serviços. A montagem as ajusta, no
  mesmo laço que acha a do campo, até os postos ficarem na divisão do censo (`population.ron`, `workforce`). Os mesmos
  bens passam a sair de mais ou de menos gente, e quem compra não muda.
- **As classes são as do censo.** Fábrica, construção e energia são indústria; transporte, comércio, banco, moradia e
  escola são serviços. Servidores, soldados e clero contam em serviços, embora não estejam em prédio nenhum.
- **As duas giram em torno de 1.** O que elas têm em comum passa para a produtividade do país, a cada volta do laço: a
  média geométrica das duas, pesada pela gente do censo, é 1. A produção de cada prédio não muda com essa passagem. Sem
  ela o laço não distingue um país pobre de dois setores pobres, e a mina, que segue só a do país, fica com a diferença.
- **Minas ficam como estão.** Elas têm o tamanho da produção de 1925. Contam na parte da indústria, e o ajuste recai sobre
  o resto.
- **Vale a partida toda.** A pesquisa continua mexendo na produtividade do país, e a dos setores a acompanha na mesma
  proporção. A diferença de 1925 não se fecha sozinha.
- **O que não resolve.** O jogo põe 40 % da gente de todo país para trabalhar. O censo alemão de 1925 conta 51 %, então a
  Alemanha fica com a divisão certa e com menos postos do que teve.
- **País sem censo** no arquivo fica com a produtividade única. **Save antigo** abre como estava.

## 4. O que isso diz sobre o atraso depois de 1950

Medido no `rd1` de 101 anos, uma rodada: a China e a Índia param cedo em 200 a 280 níveis modernos por milhão de
habitantes, e quem cresce chega a 440–570 até 1960. A informalidade sobe de 63 para 88 % do emprego na China e de
59 para 79 % na Índia. A alfabetização não separa os grupos: em 1950 a Turquia, que cresce, tem 21 %, e a China,
35 %. Gente por terra explica o salário e o trator, e pode explicar parte da informalidade. **Não está provado que
explique a renda de 2022.** A porta que fecha a obra nesses países é a demanda, e ela é sintoma de renda que cresce
pouco (`closed-doors.pt-BR.md`). A reforma chinesa de 1978 é dependência política, não meta.

## 5. Os achados da guerra e a RC1

**O hospital parece forte demais (HS1).** Medido no Nepal de 1984, com 42 % de alfabetizados: 12 a 14 anos de vida
a mais. A fórmula (`demography::health`) usa o maior valor entre hospital e escola para dizer quanto do remédio
moderno chega; com pouca escola, só o hospital libera tudo.

- *Conta*: ir de nenhum hospital à cobertura completa vale de 14 a 18 anos com 35 % de escola e medicina moderna, e
  8 a 11 com 70 %.
- Fonte: tudo o que não era renda, alfabetização e comida somou 8,7 anos entre 1940 e 1970, com vacina e controle da
  malária dentro (Preston, 1980).
- Em dois povoados da Nigéria, o serviço de saúde sozinho baixou a mortalidade infantil em 20 %, e em 87 % com a
  mãe instruída (citado por Ahonsi, 1992; é um caso só, de segunda mão).
- Não achamos fonte que meça o hospital sozinho em anos de vida.
- Conserto possível: o hospital sozinho libera 23 % (20 ÷ 87) do que falta, e a escola libera o resto. *Conta*:
  6,5 a 9 anos em vez de 14 a 18.
- **A regra: `hospital_needs_school` (desligada).** O dono aprovou em 2026-12-23. Do remédio que não chega por
  campanha, a escola libera a parte das mães que foram à escola, e o hospital mais 23 % do que falta. Com todas as
  mães na escola, ou sem hospital, a regra não muda nada. **A fonte é fraca:** dois povoados, de segunda mão. A
  tela de saúde não muda: a expectativa de vida do estado já aparece em População.

**Medida da HS1 (2026-12-23): a regra reprova em dois dos quatro itens e fica desligada, fora do perfil.** Perfil `rd1`
com `depot_ammunition` e `schools_on_account`, 60 anos, 5 pares com e sem a chave. O critério foi escrito antes.

| Item | Pedido | Medido | |
|---|---|---|---|
| Desligada | jogo igual, três hashes de 10 anos | iguais | passa |
| Vida no Nepal em 1984 | cai de 3 a 9 anos | sobe 0,2 (48,3 → 48,5; real 50,2) | **reprova** |
| 34 países com mais de 90 % de alfabetizados em 1964 | mediana muda menos de 0,3 ano em 1984 | −0,34; Itália −1,4 | **reprova** |
| País que fica mais longe da vida real de 1984 | menos de 5 anos | o pior é Omã, 1,9 | passa |

- **No mundo**, em 1984: vida −0,09 ano (mediana dos países −0,04; o que mais muda é a colônia sul-africana, −4,8) e
  população −0,14 % (mediana −0,08 %; a que mais pesa é a Índia britânica, −2,0 milhões, −0,2 %).
- **No mundo pobre** (23 países com vida real abaixo de 60 anos), o jogo dá 8,7 anos a mais que a história sem a regra e
  8,4 com ela, na média.
- **Por que o Nepal não muda:** ele quase não tem hospital. Uma sonda de um par por caso leu a cobertura de cada estado
  em 1984: Nepal 2 %, Etiópia 1 %, Afeganistão 2 %, China 11 %, Índia britânica 16 %, mundo 32 %. Sem
  `schools_on_account` os números são quase os mesmos. Só 17 % das pessoas vivem onde o hospital cobre mais gente do que
  a escola alfabetizou, e a regra quase só age ali. O caso que a motivou, um Nepal com cobertura completa, não acontece
  sozinho nesta base; o efeito nele continua sendo só *conta*.
- **Por que os países alfabetizados mudam:** com hospital para todos, a regra passa a cobrar as mães que não leem. *Conta*:
  cada ponto que falta na alfabetização custa perto de 0,2 ano, e a alfabetização do jogo para em 98,5 %, o que já dá
  perto da mediana medida.
- **O que sobra:** o excesso de vida do mundo pobre não vem do hospital, que quase não existe lá.

**O Estado pobre que baixa imposto (ES1).** `yearly_taxes` desce um degrau de 5 % da carga histórica por ano quando
o juro é menor que 4 % da receita, a dívida menor que 40 % do PIB e o caixa maior que quatro meses e meio de
receita. Não olha se faltam escola e hospital. A fonte dá razão a boa parte disso: em 51 países que cortaram gasto
militar em 1985–92, o déficit caiu 2 pontos do PIB, o gasto não militar caiu 1,6 e às vezes o imposto caiu (Clements,
Gupta e Schiff, 1997). Nos dez maiores cortes, porém, o gasto social subiu em média 2,1 pontos, nos sete com dado.

**A parte da opção C da AE1 que vira escola.** Medida da guerra, 60 anos × 5: sem encomenda de armas, os 38
países sem exército em 1925 ganham 3,7 pontos de alfabetizados até 1984. A dívida dos países sem soldado cai 5,8
pontos do PIB.

O grupo inteiro engana, porque a África do Sul sozinha responde por 0,82 do 1,35 ponto de imposto perdido. Medida
nos mesmos 5 pares, em pontos do PIB dos países somados:

| Média de 1925–84 | 38 países | sem a África do Sul | sem os 5 que mais gastavam em arma |
|---|---:|---:|---:|
| Arma que deixou de ser comprada | 1,91 | 1,76 | 0,51 |
| Imposto | −1,35 | −0,73 | −0,09 |
| Déficit | −0,62 | −0,66 | −0,28 |
| Gasto civil | −0,05 | +0,38 | +0,14 |

Os cinco são África do Sul, Etiópia, Afeganistão, Guatemala e Nepal. Sem a África do Sul, o dinheiro se divide em
cerca de 40 % para imposto menor, 40 % para déficit menor e 20 % para gasto civil. Em 1984, nos 38 países, a
alfabetização passa de 63,5 % para 67,2 %, a vida de 62,2 para 67,2 anos, e o PIB por pessoa cai de 6.437 para 6.179.

Dentro do gasto civil, sem a África do Sul, escola, hospital, obra e juro sobem 0,74 juntos e as outras compras do
Estado caem 0,38. Um par refeito com a sonda fiscal, de hash igual ao guardado, reparte esse 0,74: funcionamento de
escolas e hospitais perto de +0,46, obras +0,37, juros −0,09. É um par só: serve para repartir o total, não para ler
diferença pequena entre itens. As outras compras são serviços, transporte, papel e remédio. Não há arma nem depósito
nelas: toda a compra de arma desses países era para o depósito e já está na primeira linha. Elas caem porque ficam com
o que sobra do orçamento depois da folha, das escolas, das obras e dos juros, e a sobra encolhe com o imposto.

**O imposto baixa e não volta.** A regra só sobe o imposto quando o juro passa de 12 % da receita ou o caixa fica
negativo. O dinheiro da arma enche o caixa por alguns anos, o imposto desce, e continua embaixo depois que o caixa
volta ao normal. Na África do Sul ele cai a 65 % da carga histórica até 1939 e fica ali até 1984. Isso já acontece no
jogo de hoje, com a compra de arma: num par, 19 dos 38 países terminam abaixo da carga histórica, e nenhum subiu
depois do ponto mais baixo.

A leitura de todos os países, em 60 e 101 anos, e o motivo dos Estados Unidos estão em `docs/tax-floor.pt-BR.md`: em
2025, 113 de 141 países ficam abaixo da carga histórica.

**RC1, a comida da família como renda.** Hoje a tela e a DEP1 não contam o que a família planta para comer. O GT2
depende da mesma conta: quando a roça própria virar fazenda, a comida precisa ter valor dos dois lados.

## 6. Tabela de decisão

| | Pergunta | Opções | Recomendada |
|---|---|---|---|
| **GT1** | A escolha do método na fazenda usa o salário do campo? | A: sim, chave desligada, medir junto do GT0. B: fica a média do país | A |
| **GT2** | A fazenda de 1925 passa a ter a gente e a colheita da terra dela? | A: sim, desligada, depois de completar a tabela de colheitas e a lavoura do Brasil. B: só corrigir a colheita dos EUA. C: não mexer em 1925 | A |
| **GT3** | A gente entra e sai da fazenda aos poucos, com ganho por braço decrescente? | A: sim, só depois do GT2 medido e de achar o ritmo na fonte. B: gente fixa em 1925 | A |
| **GT4** | A roça própria vira só o que sobra? | A: sim, depois do GT3. B: fica a reserva por renda | A |
| **RC1** | A comida da família conta como renda na tela e na DEP1? | A: sim, chave própria, desligada até medir. B: não | A, antes do GT2 |
| **HS1** | O hospital sozinho libera menos remédio, e a escola o resto? | A: sim, desligada, medir nos países pobres. B: deixar como está | A, com a fonte fraca dita na regra |
| **ES1** | O imposto que baixou num ano de caixa cheio deve voltar? | A: não mexer. B: não baixar enquanto falta escola. C: baixar como hoje, e subir um degrau por ano até a carga histórica quando o caixa deixa de sobrar, com o gatilho do corte medido contra o PIB ou o gasto (`docs/tax-floor.pt-BR.md`) | C, em chave própria, desligada até medir |

Ordem: GT0 e RC1, GT1, GT2, GT3, GT4. HS1 é independente. O terceiro degrau do trator, que melhora ano a ano,
continua parado até o GT2 fechar.

## Fontes

| Dado | Fonte |
|---|---|
| Lavoura (Ackerland) e ativos no campo: Índia, Japão, EUA, França, Alemanha; lavoura do Egito e da Argentina | [Statistisches Jahrbuch 1938](https://archive.org/details/per_statistisches-jahrbuch-fur-das-deutsche-reich_statistisches-jahrbuch-fr-das-deutsc_1938_57), p. 37*–41*, com área do Instituto Internacional de Agricultura |
| Ativos do Egito, 1937 | [UN Statistical Yearbook 1948](https://archive.org/details/united-nations-statistical-yearbook_1948_1), p. 62 |
| Ativos da Argentina, 1947 | [UN Statistical Yearbook 1955](https://archive.org/details/united-nations-statistical-yearbook_1955), p. 61 |
| China, 1933 | [Maddison, *Chinese Economic Performance*](http://piketty.pse.ens.fr/files/Maddison07.pdf), p. 77, 114, 172 |
| Brasil, 1920 e 1940 | [IBGE, Censo Agropecuário 1975](https://biblioteca.ibge.gov.br/visualizacao/periodicos/320/agro_1975_v14_br.pdf), confronto dos censos |
| Área e colheita por hectare, 1909–25 | [*International Statistical Year-Book 1926*, Liga das Nações (Genebra, 1927), reprodução](https://istmat.org/files/uploads/49491/5_strany_mira_-_proizvodstvo.pdf), tabelas 7, 13 e 14, p. 38, 39 e 46 a 49 |
| Lewis 1954 | [texto](https://la.utexas.edu/users/hcleaver/368/368lewistable.pdf), p. 6–7 da reimpressão |
| Hayami e Ruttan 1969; Akino e Hayami 1973 | [14272](https://ageconsearch.umn.edu/record/14272/files/p69-24.pdf), [13486](https://ageconsearch.umn.edu/record/13486/files/21546.pdf) |
| Gripe de 1918 na Índia | [Donaldson e Keniston, preliminar](https://swlb1.aeaweb.org/conference/2020/preliminary/paper/THR2d53S), [Fenske e outros](https://warwick.ac.uk/fac/soc/economics/research/workingpapers/2020/twerp_1286_-_fenske.pdf) |
| Preston 1980 | [NBER c9667](https://www.nber.org/chapters/c9667), p. 307 |
| Ahonsi 1992, citando Orubuloye e Caldwell | [texto](https://archive.lib.msu.edu/DMC/African%20Journals/pdfs/social%20development/vol7no1/jsda007001008.txt), p. 79 |
| Clements, Gupta e Schiff 1997 | [Finance & Development](https://www.imf.org/external/pubs/ft/fandd/1997/03/pdf/clements.pdf) |

São referências citadas. Nenhuma tabela entrou em `data/`; antes disso falta conferir a licença de cada uma.
