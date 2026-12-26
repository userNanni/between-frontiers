# A composição de ofícios de 1925

Estudo de 2026-12-22, sem mudar dado nem regra. Parte do achado do print 266
(`ui-refinement.pt-BR.md`, "Achados que não são da tela"): a França começa 1925 com um terço de
funcionários (`clerk`) e menos de um quarto na terra.

**Resposta curta.** O erro é geral, não da França. Dos 50 países com mais de 2 milhões de pessoas
e dado de 1925, 44 começam com a agricultura mais de 5 pontos abaixo dele (mediana −12) e 43 com
os serviços mais de 5 pontos acima (mediana +12). O dado certo já está no repositório
(`tools/initial/workforce.csv`), mas o balanço de 1925 só o usa como reserva e teto da
agricultura. Os `clerk` vêm quase todos do comércio e dos bancos.

"Medido" é a leitura do jogo em 1º/1/1925 com o perfil `rd1`; o padrão dá quase o mesmo.

## 1. De onde vem a composição

Em `crates/bf-sim/src/econ/setup.rs`:

1. A renda de 1925 vira demanda: famílias, Estado, manutenção.
2. A demanda vira fábricas, pelo que cada nível produz (`data/economy/buildings.ron`).
3. As fábricas viram gente: vagas de cada ofício ÷ 0,4 (`WORKER_SHARE`, o trabalhador e a
   família).
4. O Estado soma 2,7 % (`STATE_SHARE`), e **toda a sobra vira camponês**.

Nenhum passo confere a parte de cada setor com o censo. Do `workforce.csv`, a agricultura entra em
dois lugares: a reserva de camponeses de subsistência e o teto de gente nas fazendas. A indústria,
os serviços e a participação não são lidos.

### Por que `clerk` fica tão alto

Medido, França, em % da força de trabalho:

| Edifício | Parte | Vagas de `clerk` |
|---|---:|---:|
| Comércio (`trade_center`) | 21,4 | 73 % |
| Bancos (`bank`) | 16,3 | 77 % |
| Telefonia (`telecom_exchange`) | 3,1 | 68 % |

- O comércio dá 49 % das vagas de `clerk`, os bancos 39 % e a telefonia 7 %.
- **Os bancos têm dois valores de desenho altos.**
  - Pela necessidade `savings`, as famílias gastam 10 % do PIB em `finance` (conta minha: 536.558
    lotes por semana contra um PIB de US$ 268,7 bi). O peso dela no dinheiro que sobra (`spare`) é
    1, igual ao dos serviços.
  - O trabalhador de banco produz US$ 3,1 mil por ano; o de loja, US$ 6,3 mil (antes da
    produtividade do país). A mesma despesa pede o dobro de gente.
- `services` reúne loja, conserto, hotel e criadagem, e quase tudo vira `clerk`: não há vaga de
  empregado doméstico.

### Por que a terra fica tão baixa

- As fazendas empregam só de 5 % a 15 % da força de trabalho nos dez países da tabela da seção 2.
  A produtividade (`tfp`) é uma só por país: o lavrador francês é multiplicado por 3,4 como o
  metalúrgico, e poucos braços bastam para a demanda.
- **Parte dos camponeses não trabalha na terra.** `TOWN_ROOM` (0,88), pensado como teto de cada
  estado, limita também o emprego do país inteiro. Nos ricos, isso deixa de 13 % a 17 % da força de
  trabalho sem vaga, e ela aparece como camponesa. Por isso o Reino Unido tem 20 % de camponeses
  com 5 % da força de trabalho nas fazendas.

## 2. Contra as fontes

**Definição.**

- As fontes contam ativos: ocupados e, em várias, desempregados. A família dependente fica fora.
- O jogo guarda população com família. Como a razão é a mesma em todo ofício (0,4), a parte de cada
  ofício já é comparável com a dos trabalhadores.
- Tirei do jogo quem não tem vaga nem subsistência ("sem vaga"). A agricultura soma as fazendas e
  a reserva de subsistência. Transporte e Estado ficam em serviços; construção e energia, na
  indústria.

Agricultura / indústria / serviços, em %:

| País | Jogo (medido) | Sem vaga | `workforce.csv` | Fonte aberta conferida |
|---|---|---:|---|---|
| França | 15 / 26 / 59 | 13 | 38 / 33 / 29 | 1926: 38,4 / 34,6 / 27,1 [S] |
| Reino Unido | 7 / 30 / 63 | 15 | 8 / 49 / 43 | 1921, Grã-Bretanha: 7,8 / 51,2 / 41,0 [S] |
| Alemanha | 14 / 27 / 59 | 15 | 30 / 41 / 28 | 1925: 30,5 / 42,1 / 27,4 [S] |
| Estados Unidos | 15 / 29 / 57 | 17 | 24 / 33 / 43 | 1920: 27,4 / 34,3 / 37,4; 1930: 22,0 / 31,1 / 44,2 [H] |
| Japão | 36 / 21 / 42 | 5 | 51 / 22 / 27 | 1920: 53,8 / 20,5 / 23,7; 1930: 49,7 / 20,3 / 29,8 [J] |
| Itália | 28 / 23 / 49 | 5 | 56 / 25 / 19 | 1921: 55,8 / 25,0 / 19,3 [S] |
| Brasil | 69 / 11 / 20 | 0 | 69 / 14 / 17 | 1920: 72,6 / 14,4 / 13,0 [B] |
| Índia | 70 / 11 / 19 | 0 | 73 / 11 / 16 | 1921: 72,2 / 11,0 / 11,4 [I] |
| URSS | 69 / 10 / 21 | 0 | 80 / 8 / 12 | 1926: 85,0 / 8,9 / 6,1 [S] |
| China | 72 / 10 / 18 | 0 | 79 / 8 / 13 | 1933, estimativa: 73,4 / 11,5 / 15,2 [W] |

As percentagens de S, H, J, B e I são conta minha sobre as contagens da fonte; quando não somam
100, o resto é "não declarado". Conferi na página original H e, em S, França, Alemanha e Itália. As
demais linhas vêm de uma leitura só, feita por um agente.

- **Pobres quase certos, ricos e médios errados.** Onde a renda é baixa, a reserva de subsistência
  segura a agricultura. Onde é média ou alta, ela quase some e nada a substitui.
- **França, se todos os "sem vaga" fossem lavradores:** 26 % da força de trabalho (conta minha),
  ainda abaixo de 38 %.
- **Fora da tabela,** os maiores desvios da agricultura contra o `workforce.csv` são Finlândia
  (−27), Polônia (−25), Dinamarca (−24) e Hungria (−23).

### Funcionários e bancos

| | Jogo, `clerk` (% dos ocupados) | Fonte (% dos ativos) |
|---|---:|---|
| Estados Unidos | 35 | escritório e vendas: 12,9 em 1920; 15,2 em 1930 [H] |
| Reino Unido | 40 | escritório e loja: 9,7 em 1921; 11,9 em 1931 [G] |
| Alemanha | 36 | empregados e servidores (`Angestellte`, `Beamte`): 17,0 em 1925 [S] |
| França | 37 | `cadres` e `employés`: 14,1 em 1926 [M] |

As categorias não são iguais, mas o jogo tem de duas a quatro vezes o que elas dão. Nos Estados
Unidos, finanças e imóveis tinham 1,9 % dos ativos em 1920 e 2,9 % em 1930 [H]; os bancos do jogo
têm 15,5 % da força de trabalho. O comércio tinha 9,8 % e 12,3 %; o do jogo tem 18,9 %.

## 3. O que isso distorce

- **Salário (medido).** O `clerk` tem peso de salário 1,4 e o operário 1,0, mas na França o
  primeiro começa com US$ 9,0 mil por ano depois do imposto e o segundo com US$ 11,3 mil. A causa
  é o banco, que rende metade por trabalhador.
- **Convocação.** Ela copia a composição (`call_up_from_all`): 33,9 % dos convocados franceses eram
  funcionários (print 266). Com a fonte, seriam perto de 14 % (conta minha).
- **Produção.** O PIB de 1925 não muda, porque a produtividade é acertada para ele. Muda o que vem
  depois: a França tem 13 % da força de trabalho no campo para mandar à cidade, em vez de 38 %, e
  outros 13 % sem vaga desde o primeiro dia. O efeito no século não foi medido.
- **Política e imposto.** `clerk` paga a taxa da classe média e pesa em grupos de interesse e
  movimentos; camponês conta como rural. Os ricos começam mais urbanos e de classe média do que
  eram. O tamanho desse efeito não foi medido.

## 4. O conserto proposto

Testei valores numa cópia dos dados, só no primeiro dia, com o `rd1`. Servem para achar a causa,
não são proposta de número:

| Variante (medido) | França, A / I / S | `clerk`, França | Desvio mediano da agricultura | dos serviços |
|---|---|---:|---:|---:|
| Hoje | 15 / 26 / 59 | 37 | −11,8 | +12,5 |
| Banco rende o dobro por trabalhador | 16 / 31 / 54 | 32 | −11,0 | +8,4 |
| `savings` com `spare` 0,3 | 15 / 31 / 53 | 32 | −11,3 | +8,7 |
| Fazenda com o dobro de gente por nível | 23 / 24 / 53 | 33 | −5,8 | +6,8 |
| As três juntas | 26 / 29 / 45 | 26 | −3,4 | +3,4 |

As três juntas fecham quase todo o desvio mediano, mas a França fica em 26 % contra 38 %, e os
Estados Unidos passam do dado (28 % contra 24 %). Valor geral não acerta país por país.

1. **Bancos (valor de desenho).** Rever o que o trabalhador de banco produz e o peso de `savings`,
   com a parte das finanças no emprego [H] como referência.
2. **Lojas (valor de desenho).** Passar parte das vagas de `clerk` para `laborer`, que hoje é o
   ofício mais próximo de criado, garçom e carregador.
3. **Fazendas (semente por país).** Uma produtividade agrícola inicial por país, tirada do
   `workforce.csv`: as fazendas produzem o mesmo com a gente do censo, e o resto da economia
   compensa para o PIB ficar igual. Pede um campo novo na região e no save.
4. **Sem vaga.** Separar o teto de cada estado do emprego do país, para `TOWN_ROOM` não criar de
   13 % a 17 % de gente parada nos ricos.

Os itens 3 e 4 cabem atrás de chave desligada. Os itens 1 e 2 mudam o catálogo, que vale o século
inteiro, e trocam os hashes de referência.

## 5. Decisão para o dono

**OF1. Como acertar os ofícios de 1925?**

- **A. Só valores gerais** (itens 1, 2 e 4). Simples, sem campo novo. A agricultura dos países
  médios e ricos continua baixa.
- **B. Só a semente por país** (itens 3 e 4). Acerta a agricultura de cada um. Bancos e lojas
  continuam grandes demais.
- **C. As duas (recomendada).** Os bancos estão errados em todo país, e a agricultura varia de país
  para país; uma não conserta a outra.

Em qualquer uma, recomendo fazer na etapa de calibração, com uma rodada de 101 anos antes de
ligar: mais gente no campo em 1925 muda a migração e o crescimento de todo o século.

Decisão do dono de 2026-12-22: C, desligada, para ligar só junto da calibração do crescimento de
1925–55.

## 6. As chaves da OF1

Cinco chaves desligadas. Desligadas, o catálogo, a semente e a hash são os de antes.

| Chave | O que faz |
|---|---|
| `bank_output_by_census` | um nível de banco faz seis vezes mais serviço financeiro com a mesma equipe |
| `shop_staff_by_census` | metade dos `clerk` de `shops` e `department_stores` vira `laborer` |
| `farm_productivity_seed` | cada país começa com a produtividade da fazenda que ocupa a gente do `workforce.csv`; o resto da economia completa o PIB |
| `jobs_beyond_town_room` | o teto de empregos por estado só espalha os empregos, em vez de cortá-los do país |
| `farm_gap_closes` | o atraso da fazenda diminui conforme as fazendas usam máquina ou adubo |

- **Bancos e lojas** têm os valores novos ao lado dos antigos em `data/economy/buildings.ron`
  (`under_switch`), trocados quando os dados carregam. O 6× é conta minha para os EUA de 1925
  chegarem perto dos 3 % do censo.
- **`farm_gap_closes`:** a cada janeiro o atraso do estado encolhe 5 % × a parte dos níveis de fazenda
  cujo método compra máquina ou adubo. Os 5 % são valor de desenho, sem fonte. Quem começa acima do
  resto da economia fica onde está.
- **Save 83:** o fator da fazenda por região (`GameWorld::farms`), vazio sem a chave.

### O que o protótipo mediu

Uma rodada por variante, sem sorteio, sobre o rd1 com a PS1 e a EF1; PIB mundial contra a mesma base
sem as chaves da OF1.

| | PIB de 1955 |
|---|---|
| Só bancos | +13,5 % |
| Só fazenda | +4,7 % |
| Só lojas | +2,3 % |
| Só empregos | +1,0 % |
| As quatro (C) | +23,4 % |

| Emprego fora da fazenda em 1995 | sem as chaves | C | C + `farm_gap_closes` | OIT |
|---|---|---|---|---|
| Itália | 89,4 % | 75,2 % | 76,7 % | 93,4 % |
| Japão | 89,3 % | 84,5 % | 86,2 % | 93,9 % |
| Reino Unido | 97,7 % | 94,2 % | 96,9 % | 97,7 % |
| Índia | 49,8 % | 45,9 % | 46,4 % | 38,0 % |

- **Por que fica desligada:** a C acerta 1925 e piora o século. O erro logarítmico médio do PIB vai
  de 0,586 para 0,755 em 1955 e de 0,825 para 1,070 em 1995. A `farm_gap_closes` não conserta isso
  (0,751 e 1,056).
- **Reino Unido:** na C ele vira exportador agrícola, porque a fazenda dos outros está atrasada e a
  dele não. A `farm_gap_closes` desfaz quase tudo; por isso liga junto.
- **Itália e Índia:** quem perde o emprego na fazenda vai para a lavoura própria, e não para a cidade
  (Itália: folha da fazenda de 6,4 para 1,3 milhões e lavoura própria de 3,1 para 6,9 milhões, 1926 a
  1995). Se faltam vagas ou falta mudança é a pergunta do próximo estudo.
- **Bancos:** o ganho não vem de os serviços crescerem mais devagar (igualando a produtividade, segue
  +13,4 %). Com quem sai preso às lojas é +9,3 %, e com menos procura por banco em vez do 6×, +10,8 %.
  O mecanismo dos 9 a 11 % que sobram não está explicado.

## 7. Os camponeses "ociosos" e a tabela da lavoura

Estudo de 2026-12-22 sobre a pergunta que a seção 6 deixou: por que quem sai da fazenda fica na lavoura
própria. Nenhum dado nem regra mudou.

**Resposta curta.** O "ocioso" do jogo é o agricultor de subsistência, não o desempregado, e a parte
da gente no campo está perto do censo com as chaves da OF1. A tabela da lavoura tem erros de dado, mas
consertá-los não tira gente do campo.

| Fazenda + lavoura própria, parte da gente que trabalha | sem a OF1 | com a OF1 | fonte |
|---|---|---|---|
| Itália, 1936 | 26 % | 50 % | 47,7 % (censo de 1936) |
| Índia, 1951 | 56 % | 50 % | ~70 % (OIT, 1956) |

**O que a tabela tem de errado** (`data/economy/buildings.ron`, por nível de grão de 50 km²):

| | no jogo | fonte |
|---|---|---|
| Máquinas do trator, lotes por ano | 4 | 96 a 270 (conta minha) |
| Combustível, toneladas por ano | 30 | 150 a 340 (conta minha) |
| Colheita a mais só pelo trator | +30 % | sem efeito provado; +0,07 em log na regressão do Banco Mundial |
| Gente poupada pelo trator | 54 % | 8 a 56 % por fazenda, mediana de ~33 % nos 12 casos da Índia |
| Grão a mais por kg de adubo | 75 kg | 8 a 12 kg (FAO, 1989: países de produtividade baixa a média, sem falta grave de água) |

- **Por isso a troca é cedo demais:** com a tabela de hoje o trator compensa até com salário zero. O
  salário de empate é negativo (−51 por semana na Índia, −39 a −125 na Itália).
- **A poupança é por fazenda que trocou, contra o animal de tração.** Os 8 % e 24 % de Olmstead e Rhode
  são do trabalho agrícola total dos EUA. Divididos pela parte das fazendas com trator (34 % em 1945,
  72 % em 1959) dão 23 a 27 % por fazenda (conta minha). Os 12 casos da Índia vão de 8 a 56 %. Contra a
  enxada a poupança é maior, uns 68 %, e serve para a África.
- **A semente não tem fonte** e fica como resíduo declarado.

**Sondas de 36 anos, uma rodada cada, sem sorteio.** Todas julgam a fazenda pelo salário rural; a
primeira linha só tem isso. "Trator" usa 270 lotes, 340 t e nenhuma colheita a mais. "Adubo" dá 10 kg de
grão por kg.

| Com a OF1 | camponeses da Índia, 1950 (mi) | empregos em fábrica e fazenda na Índia (mi) | PIB 1955 (bi): mundo | Índia | Itália |
|---|---|---|---|---|---|
| Só o salário rural | 90,7 | 76,3 | 20 598 | 1 526 | 857 |
| Trator, poupa 33 % | 88,0 | 78,5 | 20 428 | 1 560 | 830 |
| Trator, poupa 54 % | 90,8 | 76,7 | 20 484 | 1 538 | 814 |
| Adubo | 90,4 | 76,4 | 20 581 | 1 562 | 849 |
| Trator 33 % + adubo | 88,5 | 77,7 | 20 570 | 1 549 | 809 |

- **O efeito é pequeno:** 2 a 3 milhões de 91, dentro do que uma rodada só não separa do acaso. Sem a OF1
  é igual (de 101,4 para 99,8 milhões).
- **Ninguém passa fome a mais:** a população mundial de 1955 fica em 3,10 bilhões e as necessidades
  básicas em 0,67 nas cinco.
- **A Índia troca do mesmo jeito até 1950.** Com o custo da fonte o empate sobe para ~30 por semana, e o
  salário rural é 53 a 67. O que segura a troca na vida real é a mão de obra da família, que não recebe
  salário; o jogo não tem isso.
- **Limite:** nenhuma sonda foi até 2022, e a `green_revolution` (de 1965 em diante) não mudou.

**Para a calibração:** a tabela com o custo e o adubo da fonte é conserto de dado, não cura para o campo.
Muda a hash, então entra atrás de chave e com sorteio até 2022.

## 8. A saída dos camponeses da fazenda (estudo, 2026-12-22)

A seção 7 trata de quem já saiu. Esta trata da saída: de 1929 a 1933 os lugares de camponês em fazenda
caem de 3,4 para 0,6 milhão nos EUA e de 12,4 para 4,1 na China, sem crise. Nenhuma regra nem dado mudou.
Medido em 13 anos (1925 a 1937) com o perfil `rd1` de 90 chaves, **uma rodada por caso**.

**Resposta curta.** É tudo troca de método; nenhuma fazenda fecha por prejuízo. A troca vira o estado
inteiro no mesmo dia, antes de a máquina chegar, e o único ritmo é o dinheiro livre no fundo. O preço da
tabela da lavoura (seção 7) e a `method_by_input_loss` não mudam a velocidade.

### O que tira o camponês

Uma fazenda à mão tem 850 lugares de camponês por nível; mecanizada ou adubada, nenhum.

| Lugares de camponês (mil) | troca de método | desgaste de janeiro | fechadas | construídas | em dezembro |
|---|---|---|---|---|---|
| EUA, 1929 | −309 | −29 | 0 | +104 | 3 356 |
| EUA, 1930 | −971 | −46 | 0 | 0 | 2 339 |
| EUA, 1931 | −622 | −30 | 0 | 0 | 1 686 |
| EUA, 1932 | −608 | −21 | 0 | 0 | 1 058 |
| EUA, 1933 | −488 | −15 | 0 | 0 | 554 |
| China, 1929 | −2 711 | −133 | 0 | +442 | 12 395 |
| China, 1930 | −1 729 | −136 | 0 | +66 | 10 596 |
| China, 1931 | −4 859 | −145 | 0 | +11 | 5 604 |
| China, 1932 | −1 046 | −80 | 0 | 0 | 4 477 |
| China, 1933 | −294 | −66 | 0 | 0 | 4 119 |

As parcelas não fecham ao milhar, porque a sonda lê uma vez por mês. Na China um mês só de 1931 tirou
1,9 milhão.

**Contra a vida real.** Nos EUA do jogo os níveis à mão vão de 73 % (1928) a 10 % (1933): uns 13 pontos
por ano. As fazendas americanas com trator foram 3,6 % em 1920, 13,5 % em 1930, 23,1 % em 1940, 46,9 %
em 1950 e 72,3 % em 1959 (Olmstead e Rhode, tab. 1): 1 a 2,8 pontos por ano, e isso no país que
mecanizou primeiro. As medidas não são a mesma (nível de 50 km² contra fazenda), mas a distância é de
várias vezes.

### O que a troca causa

Contraprova: a mesma rodada com a fazenda presa ao método que tem.

| | com troca | fazenda presa |
|---|---|---|
| Lugares de camponês em 1936, EUA (mil) | 306 | 3 961 |
| Lugares de camponês em 1936, China (mil) | 3 493 | 19 026 |
| Renda real do camponês em 1933 (1929 = 100): EUA | 15 | 113 |
| Alemanha | 27 | 140 |
| China | 35 | 108 |
| Itália | 28 | 95 |
| Japão | 73 | 114 |
| Vendas dos EUA em 1933 (1929 = 100) | 120 | 122 |

A queda da renda do camponês nesses anos é a troca, não a Depressão. A venda do país quase não muda.

### Que regra deveria frear

| Regra | O que deveria frear | Por que não freia |
|---|---|---|
| `paid_switches` (o fundo paga a máquina) | o ritmo, pelo dinheiro | é o único freio de fato, e o fundo cresce sem parar (EUA: 77 bi em 1929, 110 em 1933) |
| Entrega da máquina | sem trator não há fazenda mecanizada | o método muda **no mesmo dia**; a máquina vira encomenda paga em 1/8 por semana e ninguém espera por ela. A fila de máquinas para obras é de 10 a 14 semanas da produção dos EUA |
| `method_usable` (insumo à venda) | falta de máquina e ferramenta | só olha a compra da semana passada e só recusa abaixo de 0,5. A máquina fica em 0,63 a 0,95 enquanto a fila cresce |
| `gradual_switches` | a troca toda em janeiro | espalha os **estados** pelos meses; dentro do estado, todos os níveis viram juntos |
| Margem de ganho (`SWITCH_MARGIN`, 10 %) | a troca que mal compensa | a mão de obra da família não entra na conta (seção 7) |

As duas do meio são a causa: **a troca não espera a máquina, e não vai nível a nível.**

### É o caso da tabela da lavoura ou da `method_by_input_loss`?

| Níveis à mão, dezembro | 1929 | 1931 | 1933 |
|---|---|---|---|
| EUA: como é hoje | 68 % | 39 % | 10 % |
| EUA: trator com custo da fonte | 69 % | 39 % | 9 % |
| EUA: `method_by_input_loss` ligada | 67 % | 44 % | 12 % |
| China: como é hoje | 64 % | 31 % | 24 % |
| China: trator com custo da fonte | 60 % | 36 % | 23 % |
| China: `method_by_input_loss` ligada | 38 % | 31 % | 25 % |

Não. O custo certo do trator dá o mesmo ritmo. A `method_by_input_loss` só afrouxa a recusa, então não
poderia frear; na China adianta a troca em cerca de um ano.

### Opções

| | O que muda | A favor | Contra |
|---|---|---|---|
| **S1** | nada | nada a fazer | cinco anos de história em vez de décadas, e uma queda falsa da renda do campo na janela da Depressão |
| **S2** | teto de níveis por ano | simples | número escolhido à mão, igual para todo país |
| **S3** (recomendada) | a troca vai nível a nível e só vale quando a máquina daquele nível é entregue | o ritmo sai da produção de máquinas do país e do que ele importa, sem número novo | a instalação tem hoje **um** método por estado: precisa de um estoque "em troca" por instalação, e muda o save |
| **S4** | S3 mais o custo da mão de obra da família na conta da troca | segura também o país pobre com máquina à venda | precisa de fonte para esse custo; depois da S3 |

A S3 vale para fábrica também, pela mesma regra. Medida depois do código: ela não atrasa a
troca (próxima seção). O custo da família, da S4, também não ("A hora da família", adiante).

### A troca nível a nível (TM1, decidida pelo dono em 2026-12-22: S3)

Chave `switch_by_level`, desligada e neutra. Save 86.

- O fundo paga os níveis que couberem no dinheiro do mês, e não mais o estado inteiro de uma vez.
- Cada nível pago segue no método antigo até chegar 90 % do equipamento dele (valor de desenho: a encomenda
  é atendida em um oitavo do que falta por semana, e o resto nunca acabaria de chegar).
- Enquanto a troca dura, o estado tem duas instalações do mesmo tipo, uma por método. Cada uma contrata,
  compra e lucra pelo seu. Vale para fazenda e para fábrica.

**Ela não atrasa a troca.** Uma rodada de 60 anos com e uma sem a chave, no perfil `rd1` mais
`call_up_from_all` e `essential_men`; níveis de fazenda à mão, em janeiro:

| | 1929 | 1930 | 1931 | 1932 | 1933 | 1934 | 1936 | 1940 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| EUA, sem | 73 % | 66 % | 47 % | 41 % | 25 % | 11 % | 9 % | 4 % |
| EUA, com | 64 % | 54 % | 43 % | 41 % | 34 % | 19 % | 16 % | 5 % |
| China, sem | 78 % | 66 % | 52 % | 32 % | 31 % | 25 % | 22 % | 13 % |
| China, com | 68 % | 60 % | 49 % | 38 % | 30 % | 28 % | 27 % | 16 % |
| Mundo, sem | 76 % | 72 % | 65 % | 57 % | 49 % | 42 % | 35 % | 23 % |
| Mundo, com | 69 % | 65 % | 59 % | 51 % | 44 % | 38 % | 32 % | 21 % |

A curva fica mais lisa: começa antes e termina um pouco depois. Mas os EUA ainda largam a lavoura à mão em
uns dez anos, contra quatro décadas nas fazendas com trator da série acima. Em 62 países a parcela à mão cai
à metade nas duas rodadas; na mediana, isso acontece **dois anos antes** com a chave.

**Por quê.**

1. A regra antiga tinha um freio escondido: o estado só trocava quando o fundo pagava todos os níveis de uma
   vez. Nível a nível, o país pobre em caixa começa logo, com o que tem.
2. A máquina atrasa pouco. Os níveis à espera nunca passam de 4 % das fazendas nos EUA e de 6 % na China, nos
   anos lidos. Pela regra da encomenda, um pedido atendido por inteiro leva umas 17 semanas (conta, não medida).

**O que mais muda.** As fábricas também trocam antes: em 1933, 138 mil níveis fora do primeiro método, contra
95 mil. O PIB do mundo fica 4,5 % maior em 1930, 6,5 % em 1935, 1,7 % em 1950 e 0,4 % menor em 1984. É uma
rodada por caso, sem faixa de ruído.

**Conclusão.** A S3 põe a máquina antes do método, mas não dá o ritmo da história, e adianta a modernização
dos anos 30. Ligada sozinha, afasta o jogo do que se queria. A etapa seguinte é a S4 (custo da
mão de obra da família na conta da troca): que ela freie é hipótese, ainda não medida. Até lá, a chave não
deve entrar no `rd1`.
A hora da família foi medida depois, na seção seguinte: não freia. A renda do camponês com a chave também
está lá.

**O custo.** 2,9 % mais instruções executadas em nove anos (1925 a 1933, um thread, medido pelo contador do
processador, porque o relógio com a máquina cheia não servia). O save cresce até 0,1 MB: 2,1 contra 2,2 MB em
1933 e 2,9 nos dois casos em 1949.

**O que a tela pode mostrar.** `GameWorld::switching.orders`, por estado e tipo de instalação: método de
origem e de destino, níveis encomendados, níveis prontos e a parte do equipamento que falta. Exemplo:
"Iowa, fazendas: 12 de 40 níveis já com trator; faltam 35 % das máquinas".

### O prejuízo real

**A regra.** Chave `switch_by_real_loss`, desligada e neutra. Vale para fazenda e fábrica.

Hoje, a instalação que dá prejuízo compara o método novo com zero: só troca quando o outro dá lucro. Entre
perder 100 e perder 50 por semana, ela fica com os 100. Com a chave, ela compara com o que perde de fato e
troca quando o outro corta o prejuízo em mais de 10 %, a mesma margem que já vale para o lucro. Quem dá lucro
decide como antes, e um método que dá lucro substitui um que dá prejuízo com ou sem a chave.

**O que muda.** Três repetições de 36 anos por caso, no perfil `rd1`, com o custo e a colheita do trator pela
fonte (as duas chaves do degrau 2). Parcela dos níveis de trigo, milho, arroz e beterraba ainda à mão, em
janeiro, mediana:

| | 1930 | 1935 | 1940 | 1950 |
|---|---:|---:|---:|---:|
| EUA, sem | 74 % | 16 % | 10 % | 7 % |
| EUA, com | 75 % | 6 % | 0 % | 0 % |
| França, sem | 96 % | 61 % | 47 % | 26 % |
| França, com | 87 % | 49 % | 23 % | 0 % |
| Índia, sem | 58 % | 13 % | 0 % | 0 % |
| Índia, com | 70 % | 13 % | 0 % | 0 % |
| China, sem | 41 % | 0 % | 0 % | 0 % |
| China, com | 41 % | 0 % | 0 % | 0 % |
| Mundo, sem | 69 % | 29 % | 16 % | 7 % |
| Mundo, com | 69 % | 27 % | 12 % | 1 % |

Ela tira do lugar as fazendas dos EUA e da França que ficavam presas num método com prejuízo. **Não conserta a
ordem dos países**: Índia e China continuam largando a lavoura à mão ao mesmo tempo que os EUA. O PIB de 1950
muda menos de 2 % nos EUA, na Índia, na China e no mundo, sem sinal firme; com três repetições, nenhuma
diferença pode passar do ruído. O efeito nas fábricas não foi medido em separado.

O protótipo da medida comparava o lucro puro. A chave compara o lucro sobre o capital, como o resto da regra,
o que só difere nos edifícios que declaram capital por método; nenhuma dessas lavouras declara.

**O que a tela pode mostrar.** Nada novo: a troca aparece como as outras.

### Só moderniza quem vende

**O problema.** A fazenda troca de método quando o novo rende 10 % mais por nível, sem olhar se há comprador. Nos
Estados Unidos, com terra parada desde 1926, a colheita possível por fazenda de trigo sobe 50 % até 1929; na história,
a colheita por área ficou quase igual (1,03).

**A regra.** Chave `staple_farms_switch_if_sold`, desligada. A fazenda de trigo, milho ou arroz só troca de método se,
no país, os níveis em uso × a parte da colheita vendida na semana passada chegarem a 90 % dos níveis prontos e em obra.
É a barra que a fazenda nova já tem de vencer, com a venda acrescentada.

- **Fora da regra:** o método que o governo manda usar, as outras lavouras e as fábricas.
- **Save:** nada muda. A conta é refeita no dia da troca com o que o save já guarda.

**O que o estudo mediu.** Perfil `rd1` com `opening_at_rest`, 1925 a 1933, dois empurrões por caso. Critério escrito
antes das rodadas. Estados Unidos, 1925 = 1:

| | sem | com | história (trigo) |
|---|---:|---:|---:|
| colheita possível por fazenda de trigo, 1929 | 1,50 | 1,12 a 1,13 | 1,03 |
| idem, 1933 | 1,97 | 1,23 a 1,24 | 0,96 |
| níveis das três fazendas que trocam, 1927 a 1933 | 880 | 75 a 84 | |

A história são médias de três safras (1923–25, 1927–29 e 1931–33) da produção por área colhida ([A]). O número de fazendas
e a comida do mundo ficam como sem a chave, dentro dos limites do critério.

**O que pesa contra.**

- **Nos Estados Unidos ela não freia: para.** De 1929 a 1933 nenhuma das três fazendas troca de método, e nada até 1933
  mostra quando a troca recomeça.
- **A terra continua sobrando:** o uso da fazenda de trigo cai a 0,55 em 1933 (sem a chave, a 0,33).
- **O milho melhora menos:** 1,31 em 1929, contra 1,01 na história.

**Ligar** depende de uma rodada além de 1933, que mostre se a modernização volta e se a comida do mundo aguenta. Até lá,
a chave não deve entrar no `rd1`.

### A hora da família (TR1, degrau 1)

**A regra.** Chave `family_hours_unpaid`, desligada. Ao pesar uma troca de método, a fazenda deixa de contar
como salário a hora dos camponeses que ela já tem: a família come trabalhando ou não. Os dois lados da conta
usam a mesma família, a do método de hoje, e só a mão de obra além dela custa salário. Fábrica não muda.

**A medida.** Perfil `rd1` de antes do #678, 60 anos, cinco repetições por caso. Mediana, com o menor e o
maior entre parênteses. Fazendas ainda à mão, em janeiro:

| | caso | 1930 | 1935 | 1940 | 1950 |
|---|---|---:|---:|---:|---:|
| Mundo | sem chave | 72 % (71–73) | 38 % (37–39) | 24 % (23–25) | 4 % (4–4) |
| Mundo | hora da família | 72 % (70–72) | 33 % (33–33) | 17 % (17–18) | 2 % (2–2) |
| Mundo | nível a nível | 65 % (65–65) | 34 % (33–35) | 20 % (20–21) | 6 % (5–6) |
| Mundo | as duas | 64 % (64–65) | 26 % (25–26) | 10 % (10–11) | 1 % (1–1) |
| EUA | sem chave | 66 % (66–67) | 11 % (10–16) | 4 % (4–4) | 3 % (3–3) |
| EUA | hora da família | 66 % (66–66) | 7 % (4–9) | 0 % (0–0) | 0 % (0–0) |
| Índia britânica | sem chave | 75 % (75–76) | 15 % (14–18) | 7 % (6–12) | 0 % (0–0) |
| Índia britânica | hora da família | 75 % (71–75) | 6 % (6–9) | 0 % (0–3) | 0 % (0–0) |
| China | sem chave | 64 % (60–66) | 24 % (20–25) | 13 % (10–14) | 0 % (0–0) |
| China | hora da família | 63 % (59–64) | 12 % (12–15) | 0 % (0–1) | 0 % (0–0) |

**O resultado é o contrário da hipótese.** A regra não freia: acelera um pouco, no mundo e em cada um desses
países. O PIB não sente: dos sete números escolhidos antes da rodada, nenhum passa do ruído.

**Por quê** (conta feita com os dados do jogo, não medida na rodada). Aos preços de base, um nível de trigo à
mão rende 4,20 milhões por ano, já sem os insumos. Com trator rende 5,44 milhões, e com trator e adubo, 7,52
milhões. Trator e combustível custam 16 mil. A troca exige ganho de 10 %, e a colheita sozinha já passa disso:

1. Com a família de graça, o trator com adubo ganha a qualquer salário. A mão de obra poupada nunca decidiu
   essa troca.
2. A regra antiga só recusava a máquina num caso: salário tão alto, ou grão tão barato, que até a fazenda com
   trator daria prejuízo. Foi essa recusa que a chave tirou. Que seja ela a causa da pressa é inferência.

**A renda do camponês.** Renda real por pessoa em julho de 1933, com julho de 1929 = 100:

| | sem chave | hora da família | nível a nível | as duas |
|---|---:|---:|---:|---:|
| EUA | 15 (14–34) | 9 (9–15) | 55 (53–57) | 10 (9–13) |
| Índia britânica | 43 (41–47) | 40 (36–42) | 46 (43–50) | 40 (38–45) |
| China | 35 (35–39) | 27 (25–31) | 47 (46–50) | 34 (33–34) |
| Itália | 29 (14–32) | 24 (15–34) | 49 (38–49) | 38 (33–47) |
| Alemanha | 26 (26–29) | 24 (24–24) | 33 (32–39) | 29 (26–31) |
| França | 85 (81–93) | 87 (84–92) | 97 (93–100) | 91 (85–96) |
| Japão | 62 (53–66) | 75 (64–86) | 47 (45–59) | 49 (38–65) |
| Brasil | 83 (74–93) | 83 (72–84) | 82 (75–86) | 82 (71–87) |

A hora da família piora a renda na China e na Alemanha; nos outros as faixas se tocam. A troca nível a nível
ajuda nos EUA, na China, na Itália e na Alemanha.

**Em aberto.** Sem chave nenhuma, a renda do camponês em 1950 fica entre 7 (Japão) e 36 (Índia, Brasil),
contra 100 em 1929. Falta ver se é gente que ficou sem fazenda ou queda de quem ainda planta.

**Conclusão.** Sozinha, a chave não serve e fica fora do `rd1`. Ela só pode frear quando a máquina deixar de
trazer colheita de graça: é o degrau 2, com preço e combustível do trator pela fonte e sem os 30 % a mais. As
duas serão medidas separadas e juntas.

**O que a tela pode mostrar.** Nada novo: a regra só muda a decisão, e o estado da troca já está em
`GameWorld::switching`.

### O custo e a colheita do trator (TR1, degrau 2)

**A regra.** Duas chaves, desligadas, para medir cada uma sozinha. Mudam só os métodos de fazenda com trator
(`under_switch` em `data/economy/buildings.ron`):

- `tractor_cost_by_source`: a máquina e o combustível que a fazenda gasta por ano, pela terra que ela usa.
- `tractor_harvest_by_source`: o trator sozinho não aumenta a colheita; adubo e semente continuam aumentando.

**De onde vem cada número**, para um nível de trigo (50 km²), por ano:

| | jogo | pela fonte | fonte |
|---|---:|---:|---|
| máquina, lotes | 4 | 270 | tratores por fazenda em 1953–55 e gasto com compra e conserto em 1955 (US$ 1,1 bilhão) |
| combustível, t | 30 | 340 | levantamento de combustível da mesma época |
| colheita a mais, só com trator | +30 % | 0 | nenhuma fonte sustenta os 30 % |

- **O custo** é o dos EUA de 1953 a 1955: USDA, *Statistical Bulletin* 258 (tratores) e 344 (combustível); Olmstead
  e Rhode (2001) para o gasto; deflator do PIB do FRED. A conversão para o nível do jogo é conta nossa. Com a
  densidade de tratores de 1940 daria 96 lotes e 150 t. Arroz e beterraba usam menos terra por nível e pagam na
  mesma proporção (135 e 170; 22 e 27).
- **A colheita.** Olmstead e Rhode dizem que há ganho por plantar e colher na hora certa, sem número. Estudos do
  Paquistão supõem de zero a 15–25 %, sem medição (OIT, 1973). A regressão do Banco Mundial não prova efeito.
  Sem número com fonte, fica zero.
- **Limite.** O preço de entrada da troca é uma parte do valor que o método produz, não do preço da máquina. Por
  isso o trator mais caro pesa na conta de todo ano, mas não encarece a entrada.

**O que muda no jogo.** 60 anos no perfil rd1, cinco repetições por caso; mediana, com a menor e a maior entre
parênteses. Níveis de fazenda ainda à mão, em % do mundo, em janeiro:

| caso | 1930 | 1935 | 1940 | 1950 | 1959 |
|---|---:|---:|---:|---:|---:|
| como hoje | 72 (71–72) | 37 (37–39) | 22 (21–22) | 4 (4–4) | 2 (2–2) |
| custo pela fonte | 71 (71–72) | 37 (37–38) | 22 (21–23) | 4 (4–4) | 2 (2–2) |
| colheita pela fonte | 70 (69–70) | 36 (35–37) | 20 (20–22) | 4 (3–4) | 2 (2–2) |
| custo e colheita | 71 (70–71) | 36 (35–37) | 20 (20–21) | 4 (3–4) | 2 (2–2) |
| hora da família | 71 (71–71) | 33 (31–33) | 15 (14–15) | 2 (2–2) | 1 (1–1) |
| os três | 69 (69–70) | 32 (31–33) | 15 (14–16) | 2 (2–2) | 1 (1–1) |

- **O que a tabela conta.** Todos os níveis da agricultura: lavoura, plantação, leite, pesca, floresta e criação. "À
  mão" é o nível que emprega camponês; floresta e criação nunca empregam e entram sempre do outro lado. Por isso a
  tabela serve para comparar os casos entre si, não como a parte das fazendas com trator, e a comparação abaixo com
  a vida real é só de ordem de grandeza. A conta só das lavouras que têm trator sai com a próxima medida.
- **O ritmo continua rápido demais.** Collins (2010, tabela 1) dá aos animais 96,5 % da força de tração do mundo
  em 1930 e 86,3 % em 1948/49; no Extremo Oriente, perto de 100 % nas duas datas. No jogo, Índia e China não têm
  mais fazenda à mão em 1950. As duas medidas não são iguais (força de tração e níveis de fazenda), mas a
  distância é grande demais para vir daí. Nos EUA, 23,1 % das fazendas tinham trator em 1940 e 72,3 % em 1959; no
  jogo, só 4 % dos níveis americanos estão à mão em 1940.
- **O dinheiro da máquina não é o freio.** Gastar 68 vezes mais máquina e 11 vezes mais combustível quase
  não atrasa a troca, porque o jogo compara isso com os braços que o trator dispensa: 975 postos viram 445.
- **O adubo também não explica.** Noutra medida (36 anos, três repetições), com custo, colheita e o adubo no preço
  da fonte, o mundo fica com 61 % à mão em 1930, 33 em 1935, 19 em 1940 e 4 em 1950.
- **A renda do camponês em 1933** (julho de 1929 = 100), de hoje para custo e colheita juntos: EUA 15 → 16, Índia
  42 → 42, China 35 → 38, Alemanha 26 → 26. Com a hora da família também: 9, 36, 28 e 23.
- **Índia e China em 1950** não mudam: colheita vendida 2 071 → 2 062 e 2 463 → 2 445 (milhões por semana, a preços
  de 1925); necessidades básicas atendidas 0,72 → 0,72 e 0,62 → 0,62.
- **O PIB** de 1950 (mundo, EUA, Itália, Índia, China) não sai do ruído em nenhum caso. O dos EUA em 1933 cai 0,4 %
  só com a colheita e 1,0 % com os três.

**O que falta.** O próximo suspeito são os braços dispensados, 54 % no jogo. Por fazenda que troca o animal pelo
trator, as fontes da seção 7 dão menos da metade: 23 a 27 % nos EUA, e mediana de 24 % nas 24 comparações da Ásia
(Pingali, Bigot e Binswanger, apêndice do cap. 11; de 56 % a menos a 13 % a mais). Os 33 % da seção 7 são só dos 12
casos da Índia. Contra a enxada a economia é de uns 68 %. Este passo vem em chave própria. A sonda da seção 7, com
33 %, sugere que ele sozinho também não segura a troca na Índia. Depois vem o que a regra não tem: tamanho da
fazenda, crédito, importação da máquina e quem a conserte.

### Os braços que o trator dispensa

**A regra.** Chave `tractor_hands_by_source`, desligada. A fazenda de trigo, milho, arroz ou beterraba que troca o
animal pelo trator dispensa 24 % dos braços, e não 54 %: dos 975 postos do nível à mão ficam 741, em vez de 445.

- **Fonte:** a mediana das 24 comparações da Ásia (Pingali, Bigot e Binswanger, apêndice do cap. 11), que cai dentro
  dos 23 a 27 % dos EUA (seção 7). As comparações vão de 56 % a menos a 13 % a mais.
- **Quem fica:** só muda o número de trabalhadores rurais (380 → 676). Operários, engenheiros e donos continuam os
  mesmos. Essa repartição é escolha de desenho, sem fonte.
- **Adubo:** o método com adubo tem os mesmos postos do método só com trator, com e sem a chave.
- **Fora da regra:** o método de 1965 (`green_revolution`), que soma colheitadeira e herbicida. A fonte mede só a
  troca do animal pelo trator.
- **Efeito no jogo:** ainda não medido.

### O nível novo

**O que já era igual.** O nível novo e a fazenda que troca usam o mesmo preço, o mesmo salário (com o do estado, se a
`wage_by_scarcity` estiver ligada), a mesma produtividade e as mesmas travas. A única diferença é a hora da
família: com a `family_hours_unpaid`, a troca não conta salário para os camponeses da fazenda, e o nível novo conta.

**A regra.** Chave `new_level_family_hours`, desligada; só age com a `family_hours_unpaid`. O nível novo também não
conta salário para a sua família: os camponeses que o método à mão emprega, até o número de camponeses parados no
estado. Sem camponês parado, a conta é a de hoje. O retorno que decide se a obra sai usa essa mesma conta, então
pode abrir terra à mão onde hoje, com o salário cheio, o nível daria prejuízo.

**Limite.** Sem a `switch_by_level`, o nível novo entra no método que o estado já usa, qualquer que seja o escolhido.
O efeito no jogo ainda não foi medido.

### O ritmo da troca para o trator
**O problema.** Custo, colheita, braços e hora da família pela fonte não freiam a troca: basta ganhar 10 % para o estado
inteiro querer o trator, e o único limite é o dinheiro. Nos Estados Unidos, as fazendas com trator foram de
3,6 % em 1920 a 72,3 % em 1959.

**A regra** (escolha do dono em 2026-12-23, TR1a). Chave `tractor_pace_by_gain`, **desligada** e neutra; save 100. Vale para
trigo, milho, arroz e beterraba, na troca e no nível novo. O ganho de 10 % continua exigido; a regra só limita quantos níveis
do país passam ao trator por mês.
- A parte `s` dos níveis com trator procura `logit(7,4 %) + T(ano) − 1,77 · ln(c / c dos EUA em 1925)`, com `c` = preço da
  máquina sobre o salário do campo, seguido com atraso de doze meses.
- `T(ano)` são os efeitos de ano da tabela 5 da fonte, contados de 1925: 1,03 em 1930, 1,17 em 1940, −0,04 em 1945, 1,42 em
  1950, 1,71 em 1954 e 2,48 em 1959. Reta entre esses anos; depois de 1959, fica no último, porque a tabela acaba.
- O logit não anda mais de 0,28 por ano. A regra nunca desfaz troca: quando o alvo cai, ela só para.
- A cota (`econ/quota.rs`) guarda o que não foi usado por até doze meses, ou até completar o primeiro nível, porque cada
  estado olha o método uma vez por ano. Outro tipo de prédio pode usar a mesma cota.

**Reprovou no critério escrito antes, e entra assim mesmo, desligada.** Foi medida duas vezes, sobre o pacote do campo e sobre
o `rd1` puro, e nas duas sobra trator nos EUA de 1940 e no Japão e falta na França de 1960. No `rd1` puro o PIB do mundo não
muda; sobre o pacote, cai 5 a 5,8 % em 1950. As tabelas estão abaixo.

O método que o governo fixa não gasta cota, e a obra que ele pede sem fixar método começa à mão. Voltar ao animal é livre.

**1925.** Os Estados Unidos partem com 7,4 % dos níveis no trator e a mesma colheita. Os outros países partem de zero **por
falta de fonte lida, não por história**.

**Fraquezas conhecidas.** A fonte conta fazendas; o jogo conta níveis. A equação é de estados americanos, e usá-la entre
países é extrapolar. A fonte usa o aluguel da máquina, cujo desgaste caiu de 13,3 % para 5,6 % entre 1925 e 1960; o jogo só
tem o preço. O teto de 0,28 é o intervalo mais rápido entre 63 do censo americano. A troca dessas lavouras passa a ser nível a
nível.

Fonte: Olmstead e Rhode, "Reshaping the Landscape: The Impact and Diffusion of the Tractor in American Agriculture,
1910–1960", *Journal of Economic History* 61(3), 2001, tabelas 1 e 5.

**Primeira medida, de duas regras que não ficaram** (2026-12-23): perfil `rd1` com `farm_wage_picks_method`, `farm_by_land`,
`farm_levels_put_back` e `hand_farms_last`, 3 pares de 36 anos (mediana) e uma rodada de 101 anos por caso. **As duas
reprovam**: a simples fica lenta demais, a do ganho rápida demais. O que vem depois de 1960 é rodada única.
- **Simples**, por imitação: `L · 0,11/12 · s · (1 − s)` níveis por mês, com `L` = níveis das quatro lavouras. 0,11 por ano é o
  crescimento do logit nos Estados Unidos de 1920 a 1959. Quem não tem nenhum conta como 0,1 %, estimativa sem fonte.
- **Do ganho, com erro**: a de hoje com `0,094 · anos` no lugar de `T(ano)`.

| % com trator | fonte ou teto | sem regra | simples | do ganho, com erro |
|---|---|---|---|---|
| EUA, estados próprios, 1930 | 13,5 | 38 | 9 | 19 |
| 1940 | 23,1 | 100 | 13 | 46 |
| 1950 | 46,9 | 100 | 23 | 62 |
| 1959 | 72,3 | 100 | 39 | 85 |
| Índia, 1950 | até 5 | 100 | 0,4 | 10 |
| China, 1950 | até 5 | 100 | 0,4 | 7 |
| Japão, 1950 | até 5 | 100 | 0,2 | 18 |
| França, 1950 e 1960 (rodada única) | 5–20 e 35–80 | 100 e 100 | 0,1 e 0,1 | 12 e 48 |
| Alemanha, 1950 e 1960 (rodada única) | 5–20 e 35–80 | 100 e 100 | 0,4 e 1,1 | 24 e 49 |

Contra o caso sem regra, o PIB do mundo de 1950 fica 5,5 % menor na simples e 5,1 % na do ganho, e a comida das quatro
lavouras 31 a 41 % maior.

**O erro, achado depois da medida.** O 0,094 por ano é a média de 1920 a 1959, e a regra parte de 1925: o salto de 1920 a 1925
já está nos 7,4 % da partida e entra de novo. Até 1940 somava 1,41 em vez de 1,17; até 1950, 2,35 em vez de 1,42.

**A regra de hoje, medida.** A correção foi só essa. A previsão foi escrita antes de rodar: a regra aplicada à razão
preço/salário medida na versão com o erro. Mesma base, 3 pares de 36 anos; previsão em % do mercado inteiro.

| | critério | medido | mercado, previsto | mercado, medido |
|---|---|---|---|---|
| EUA, estados próprios, 1930 | 13,5 ± 8 | 22,6–23,6, **não** | 22 | 18 |
| 1940 | 23,1 ± 8 | 48,0–50,4, **não** | 46 | 45 |
| 1950 | 46,9 ± 8 | 45,0–47,4 | 47 | 43 |
| 1959 | 72,3 ± 8 | 66,1–69,0 | 77 | 74 |
| Índia, 1940 e 1950 | até 2 e 5 | 2,1–2,2 **não** e 3,5 | 2,1 e 3,7 | 2,1–2,2 e 3,5 |
| China, 1940 e 1950 | até 2 e 5 | 1,7 e 2,5 | 1,7 e 2,7 | 1,7 e 2,5 |
| Japão, 1940 e 1950 | até 2 e 5 | 3,0–3,4 e 5,7–5,9, **não** | 3,2 e 7,0 | 3,0–3,4 e 5,7–5,9 |
| França, 1950 e 1960 | 5–20 e 35–80 | 6,8–7,4 e 20–22 **não** | 9 e 32 (1959) | 6,8–7,4 e 20–22 |
| Alemanha, 1950 e 1960 | 5–20 e 35–80 | 9,7–9,9 e 25–28 **não** | 10 e 28 (1959) | 9,7–9,9 e 25–28 |

O PIB do mundo de 1950 fica 5,0 a 5,8 % menor que sem regra. A previsão listou que os EUA (1930 e 1940), o Japão e a Índia
reprovariam. **Deixou de listar a Europa de 1960**, que a própria tabela dela já mostrava abaixo do piso.

No pacote, o excesso dos EUA em 1940 vem da razão preço/salário, que cai à metade porque o salário do campo sobe. O atraso da Europa é da
própria equação, que é americana.

**A regra de hoje sobre o `rd1` puro** (2026-12-23): `rd1` contra `rd1` + `tractor_pace_by_gain`, 3 pares de 36 anos, mesmo
critério. **Também reprova.** Menor e maior das três rodadas, % com trator:

| | critério | `rd1` | com a regra | |
|---|---|---|---|---|
| EUA, estados próprios, 1930 | 13,5 ± 8 | 27–33 | 16,6–16,9 | passa |
| 1940 | 23,1 ± 8 | 100 | 37,2–38,3 | **não** |
| 1950 | 46,9 ± 8 | 100 | 46,7–46,8 | passa |
| 1959 | 72,3 ± 8 | 100 | 76,2–76,7 | passa |
| Índia, 1940 e 1950 | até 2 e 5 | 100 e 100 | 2,5–2,6 e 4,0 | **não** em 1940 |
| China, 1940 e 1950 | até 2 e 5 | 100 e 100 | 2,7–2,8 e 4,8–4,9 | **não** em 1940 |
| Japão, 1940 e 1950 | até 2 e 5 | 100 e 100 | 8,7–8,8 e 12,1–12,3 | **não** |
| França, 1950 e 1960 | 5–20 e 35–80 | 100 e 100 | 8,3–8,6 e 21–23 | **não** em 1960 |
| Alemanha, 1950 e 1960 | 5–20 e 35–80 | 100 e 100 | 23,5–23,8 e 53–54 | **não** em 1950 |
| Camponeses empregados, 1926 a 1931, França | −10 a −3 % | +7 a +9 % | +18 a +20 % | **não** |
| Alemanha | −8 a −1 % | −58 a −47 % | +7 a +10 % | **não** |
| Comida das quatro lavouras, 1940 e 1950 | não cai mais de 5 % | – | +10 a +11 e +9 % | passa |

A população do mundo sobe 0,4 % em 1940 e 0,6 % em 1950. O PIB do mundo fica igual: 0,0 a +0,3 % em 1940 e −0,4 a 0,0 % em
1950. Por país, mediana em 1950: Reino Unido −4,2 %, Japão −2,0 %, Estados Unidos −1,1 %, China +1,8 %, Brasil +3,2 %. A
previsão, escrita antes, era de queda de 2 a 8 % no PIB do mundo: **errou**, e a causa não foi medida.

## Fontes e direitos

Só números isolados, com citação; nenhuma tabela entrou no repositório. Nada de JST nem de COW.

- **[S]** *Statistisches Jahrbuch für das Deutsche Reich 1936*, tab. 15, p. 35\*–38\*, e tab. 18,
  p. 19 ([archive.org](https://archive.org/details/per_statistisches-jahrbuch-fur-das-deutsche-reich_statistisches-jahrbuch-fr-das-deutsc_1936_55)).
  Ocupação principal, com desempregados, convertida ao esquema alemão de 1933. Na URSS, a indústria
  inclui domésticos. Direitos não declarados.
- **[H]** *Historical Statistics of the United States, Colonial Times to 1970*, D 152–166 (p. 138)
  e D 182–198 (p. 139)
  ([census.gov](https://www2.census.gov/library/publications/1975/compendia/hist_stats_colonial-1970/hist_stats_colonial-1970p1-chD.pdf)).
  Obra do governo dos EUA, domínio público. Energia e água ficam com o transporte, em serviços.
- **[A]** USDA, *Agricultural Statistics 1936*, tab. 1 (p. 6, trigo) e tab. 37 (p. 33, milho). Obra do governo dos EUA,
  domínio público.
- **[J]** IPSS, tab. 8-7, do censo do Japão
  ([ipss.go.jp](https://www.ipss.go.jp/syoushika/tohkei/Data/Popular2026/T08-07.files/sheet001.htm)).
  Energia e água em serviços. Licença não declarada na tabela.
- **[B]** *Anuário Estatístico do Brasil 1936*, tab. XV, p. 55
  ([IBGE](https://biblioteca.ibge.gov.br/visualizacao/periodicos/20/aeb_1936.pdf)). Base: 8,8
  milhões com profissão nomeada; quem está em "Diversas" ficou fora. Licença não declarada.
- **[I]** *Census of India 1931*, vol. I, cap. VIII, Subsidiary Table IV
  ([archive.org](https://archive.org/details/in.ernet.dli.2015.56018)). O item declara
  "Out_of_copyright".
- **[W]** Harry Wu (2016), tab. 1 e 4
  ([Hitotsubashi](https://econ-review.ier.hit-u.ac.jp/wp-content/uploads/files/2016-67/keizaikenkyu6701047.pdf)).
  Estimativa, não censo; outras na mesma tabela dão a agricultura entre 76 % e 80 %. Licença não
  verificada.
- **[G]** *Statistical Abstract for the United Kingdom 1913–1934*, p. 112
  ([archive.org](https://archive.org/details/annual-abstract-of-statistics-gb_1913-1934_79)).
  Direitos não declarados.
- **[M]** Marchand e Thélot (1991), p. 175 e 186–187
  ([INSEE](https://www.bnsp.insee.fr/ark:/12148/bc6p06x16jw.pdf)). © INSEE, reprodução proibida sem
  autorização: a série não pode entrar nos dados. A reconstrução dá 34,1 % na agricultura em 1926,
  contra 38,4 % em S.
- **Seções 7 e 8:** Olmstead e Rhode, *Reshaping the Landscape*, 2001
  ([autor](https://faculty.econ.ucdavis.edu/faculty/alolmstead/Recent_Publications/Reshaping_the_Landscape.pdf));
  Pingali, Bigot e Binswanger, *Agricultural Mechanization and the Evolution of Farming Systems in
  Sub-Saharan Africa*, apêndice do cap. 11 e tab. 7.4
  ([Banco Mundial](https://documents1.worldbank.org/curated/en/347731468914757627/pdf/Agricultural-mechanization-and-the-evolution-of-farming-systems-in-sub-Saharan-Africa.pdf));
  ISTAT, *VIII Censimento 1936*, vol. IV, Relazione
  ([ISTAT](https://ebiblio.istat.it/digibib/Censimenti%20popolazione/censpop1936/IST0005815vol4parte1_Relazione/IST0005815_Vol4_Professioni_Parte1_Relazione+OCR_ottimizzato.pdf));
  *The Agricultural Labour Inquiry in India*, *International Labour Review* 73 (4), 1956; FAO, *World
  Agriculture*, para a resposta ao adubo. Medianas e conversões são contas minhas.
