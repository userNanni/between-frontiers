# Guerra: forças, frentes, suprimento e paz

Estado: desenho, contrato e dados da fase 5, **fora da simulação**. O contrato está em
`crates/bf-sim/src/war/`, o catálogo em `data/military/units.ron`, as regras de combate em
`data/military/rules.ron`, as forças de 1925 em `data/scenario/1925/forces.ron` e as invariantes em
`crates/bf-sim/tests/war_1925.rs`. `GameData` carrega os três arquivos (campo `war`); nada no tick
os lê, nada entra no save nem no hash.

A guerra segue os princípios do projeto: pouco sorteio (nenhum, nas funções deste contrato), causa
visível (todo resultado sai com a decomposição termo a termo), determinismo e ponto fixo (`Fixed`).
Ela nasce da escada de crise de `history-rails.pt-BR.md`, nunca de declaração seca, e a pressão
histórica age só na decisão de atacar, nunca no resultado.

## A ideia em uma frase

Uma força é **gente** (homens em idade militar, tirados da pirâmide e do trabalho) mais
**equipamento** (os bens militares que a economia fabrica) mais **treino**; mantê-la custa bens
toda semana, e esses bens têm de **chegar** à frente pela rede de transporte. Quem fabrica, paga e
entrega mais ganha, salvo terreno, ar e mar contrários. A guerra é ganha ou perdida na economia.

## Forças em quatro domínios

| Domínio | Elemento (unidade de conta) | O que o catálogo dá por elemento |
|---|---|---|
| Terra | 1.000 homens | equipamento por bem, consumo semanal, semanas de treino, classe de mobilidade, papéis (antiaérea, engenharia) |
| Mar | 1 navio | tripulação, tonelagem, custo por tonelada, papéis (canhão, torpedo, antissubmarino, antiaérea, aviões a bordo, carga), velocidade |
| Ar | 1 avião | tripulação e pessoal de terra, custo, papéis (ar-ar, ataque ao solo, bombardeio estratégico, ataque naval, reconhecimento, carga), alcance |
| Estratégico | 1 arma, lançador ou satélite | custo, guarda e manutenção; fora das frentes |

O elemento é só a unidade de conta. Formação (divisão, frota, ala) é agrupamento de comando e de
tela, decidido abaixo; as funções recebem elementos somados.

### Tipos e gerações

Um tipo é um **papel** que atravessa o século; a tecnologia não cria tipo novo, cria **geração** do
mesmo tipo, com outro equipamento e outros atributos. O caça de 1925 e o de 2025 são o mesmo tipo
em gerações diferentes. É o corte contra a planilha: 33 tipos, cada um com 1 a 5 gerações.

| Domínio | Tipos (tecnologia de entrada → gerações) |
|---|---|
| Terra (11) | `irregular` (milícia e guerrilha; sem tecnologia); `garrison`; `infantry` (`machine_gun` → `arms_mass_production`, `guided_missile`); `light_infantry` (montanha, selva, fuzileiro; `machine_gun` → `arms_mass_production`, `guided_missile`); `cavalry`; `artillery` (→ `motor_vehicle`, `guided_missile`, `precision_guided_munitions`); `engineers` (→ `earthmoving_machinery`); `anti_air` (`aviation` → `radar`, `guided_missile`); `armor` (`tank` → `armored_warfare`, `composite_armor`); `mechanized` (`motor_vehicle`, motorizada → `armored_warfare`, mecanizada → `composite_armor`); `airborne` (`stressed_skin_aircraft` → `gas_turbine`, aeromóvel) |
| Mar (9) | `battleship` (encouraçado e cruzador de batalha); `carrier` (`aircraft_carrier` → `jet_engine`, `nuclear_power`); `cruiser` (→ `guided_missile`); `destroyer` (→ `radar`, `guided_missile`); `submarine` (→ `nuclear_submarine`, `cruise_missile`); `escort` (aviso, corveta, fragata; → `radar`, `guided_missile`); `coastal` (navio de defesa costeira, torpedeiro, canhoneira, monitor); `mine_warfare`; `transport` (transporte e desembarque) |
| Ar (8) | `fighter` (`aviation` → `stressed_skin_aircraft`, `jet_engine`, `guided_missile`, `stealth_aircraft`); `attack` (bombardeiro tático; → `stressed_skin_aircraft`, `jet_engine`, `precision_guided_munitions`, `satellite_guided_munitions`); `strategic_bomber` (`strategic_bomber` → `jet_engine`, `cruise_missile`, `stealth_aircraft`); `patrol` (reconhecimento e patrulha marítima; → `radar`, `jet_engine`); `air_transport` (→ `stressed_skin_aircraft`, `jet_engine`); `naval_aviation` (`aircraft_carrier` → `stressed_skin_aircraft`, `jet_engine`); `helicopter` (→ `precision_guided_munitions`); `drone` (`armed_drone` → `loitering_munition`) |
| Estratégico (5) | `ballistic_missile` (→ `hypersonic_glide_vehicle`); `missile_submarine` (`nuclear_submarine` + `ballistic_missile`); `nuclear_warhead` (`atomic_bomb` → `thermonuclear_weapon`); `satellite` (`artificial_satellite` → `gps`); `missile_defense` |

**Quantos o jogo aguenta.** O Victoria 3 tem cerca de 20 tipos de unidade e o Cold War Era 34
(abaixo); o Hearts of Iron passa de 100 com variantes. A conta da tela: o jogador lê uma formação
por linha com ícone por tipo, e acima de uns 10 tipos por domínio a linha deixa de caber e a escolha
vira planilha. Proposta: **33 tipos no catálogo, nunca mais de 11 por domínio, e no máximo 20 à
mão em qualquer década**, porque as gerações de um tipo substituem umas às outras e os tipos de
entrada tardia (drone, satélite, míssil) chegam quando os de cavalaria e costeiro já saíram de uso.
A primeira fatia jogável da fase 5 usa os 22 tipos de 1925–1945 (sem os estratégicos, o
helicóptero e o drone).

### De onde sai cada atributo

Nenhum atributo de combate é um número solto por tipo: ou é equipamento (que a economia fabrica e
o jogador paga), ou é uma regra única de `rules.ron` aplicada a ele.

| Atributo | Regra | Onde |
|---|---|---|
| Poder de fogo em terra | soma do equipamento que a unidade de fato tem (o preenchimento fica à vista: o que tem sobre o que deveria ter), na unidade de cada bem, vezes o peso de fogo do bem (`fire_per_unit`) | `rules.ron`, um peso por bem; o lote é US$ 1.000 a preço-base, então equipamento mais caro (geração nova) é mais fogo |
| Proteção | parcela do valor do equipamento em blindados, vezes `protection_per_armor_share`, até o teto | `rules.ron` |
| Fogo naval | valor do equipamento do navio em lotes vezes a parcela do papel (canhão, torpedo, antissubmarino, antiaérea, antinavio): um encouraçado é casco e canhão, um contratorpedeiro é torpedo e antissubmarino; a geração nova custa mais e atira mais | papéis no tipo |
| Resistência do navio | tonelagem: dano em toneladas afunda o navio quando passa da sua tonelagem | tipo |
| Poder aéreo | custo do avião em lotes vezes a parcela do papel | papéis no tipo |
| Treino | semanas de treino do tipo; o fator vai do piso (recruta) a 1 (treino completo) | `rules.ron`, `training_floor` |
| Mobilidade | classe (a pé, cavalo, roda, lagarta, estática) → velocidade e efeito do terreno | `rules.ron`, tabela por classe e terreno |
| Consumo | consumo explícito do tipo (comida, forragem, combustível, munição de treino) mais a manutenção do equipamento, `maintenance_per_mille` do valor por semana; em combate a munição multiplica por `combat_ammunition`, em marcha o combustível por `moving_fuel` | tipo e `rules.ron` |

Exemplo da conta aberta, um elemento de infantaria de 1925 (`infantry`, 1.000 homens): equipamento
100 lotes de `small_arms` e 20 de `artillery`; fogo = 100 × 1 + 20 × 4 = 180 (com os pesos de
`rules.ron`); proteção 0; consumo semanal: 5 t de `processed_food`, 1 lote de `clothes`, 1 lote de
`ammunition` em paz, mais 0,24 lote de manutenção (2 por mil de 120 lotes); em combate, 10 lotes de
munição.

Os números de equipamento, consumo, tonelagem e custo por tonelada são **parâmetros de desenho**,
não dados históricos: ordens de grandeza a calibrar contra a produção bélica e o gasto militar dos
anos 1930 (o teste de calibração abaixo). Eles ficam marcados assim em `units.ron`.

## Como se luta

### Gente: quem pode ser mobilizado

`war::mobilizable` recebe a pirâmide de homens por faixa de idade (qualquer faixa; dentro de uma
faixa a idade é uniforme) e a lei de conscrição:

- **Em idade:** homens entre `service_age` (18 a 45 em `rules.ron`), com as faixas cortadas na
  proporção.
- **Chamáveis:** em idade × efeito `conscription` da lei em vigor (`volunteer_army` 2 %,
  `selective_service` 30 %, `universal_service` 80 %, de `data/politics/laws.ron`).
- **Reservados:** parte dos chamáveis que fica no trabalho essencial (`reserved_share`, 400 ‰; no tick,
  só com a chave `essential_men`, sobre os homens em idade).
- **Disponíveis:** chamáveis − reservados − já em serviço. Cada homem mobilizado sai da força de
  trabalho; a economia sente a falta na semana seguinte.

A pirâmide entra como lista de faixas, sem depender do tipo da demografia nova (PR #54): quando ela
entrar na `main`, a ligação é uma conversão.

**Reserva e milícia.** São homens treinados fora do serviço: a milícia suíça, a Guarda Nacional e
as reservas organizadas americanas, o Exército Territorial e a reserva britânicos, a milícia ativa
canadense e as forças cidadãs australianas. Em `forces.ron` são linhas com `reserve: true`, à
parte do exército em serviço. `war::call_up` chama a reserva:
- ela se apresenta em partes iguais ao longo de `reserve.call_up_weeks` (4 em `rules.ron`);
- chega com `reserve.training` de treino (70 %), parâmetro de desenho;
- cada reservista que se apresenta sai da força de trabalho, como o mobilizado.

É assim que a Suíça, sem exército permanente, tem meio milhão de homens em um mês.

### Suprimento: o que chega à frente

`war::supply` recebe a necessidade semanal da frente em toneladas e o caminho até ela como trechos
(modo, quilômetros, capacidade em toneladas-quilômetro por semana):

- **Vazão de um trecho:** capacidade ÷ distância. A frente recebe a vazão do **gargalo** (o menor
  trecho), menos a perda de cada trecho por modo (o caminhão gasta parte do que leva, `road` perde
  mais que `rail`; o mar perde para submarino e bloqueio, que entram como perda extra do trecho).
- **Preenchimento:** entregue ÷ necessário, até 1. Sai também qual trecho é o gargalo, que é o
  que a tela mostra ("a ferrovia de Brest a Minsk leva 60 % do que a frente pede").
- A capacidade vem do bem `transportation` dos estados por onde o caminho passa
  (`infrastructure.pt-BR.md`): a guerra compra transporte no estado como qualquer comprador, e o
  que a frente leva falta às fábricas. `tkm_per_transport_lot` converte o lote de transporte em
  toneladas-quilômetro.

Mais capacidade nunca entrega menos (teste de propriedade).

#### O caminho até a frente (FN1, chave `supply_path`, desligada)

Com a chave e a `war`, o suprimento de cada lado em cada segmento é a munição que o mercado
entregou vezes o que a rota leva até ali (`war::supply_path`, `calc::supply`):

- **Rota:** da capital, pelos estados que o país controla, até o estado que ele tem no segmento,
  a mais curta pela distância entre os centros dos estados. A frente cuja terra não chega à
  capital começa num porto que o país controla lá, depois de um trecho de mar desde os portos de
  casa (o grafo das zonas de mar; `overseas_km` sem ele).
- **Capacidade de um trecho:** o transporte que o estado em que o trecho entra usou na semana
  anterior, em lotes, vezes `requisition` (a parte que o exército toma) e
  `tkm_per_transport_lot`. As rotas que entram no mesmo estado dividem a capacidade pelas
  toneladas-quilômetro que cada uma pede ali. O trecho de mar não tem limite.
- **Necessidade:** `need_kg_man_day` por homem no segmento, por semana.
- **Cortada:** a frente sem rota recebe `cut_off` da necessidade (o que a tropa leva e tira da
  terra).

Valores de desenho em `data/military/rules.ron`: 10 kg por homem por dia, o exército toma 30 % do
transporte do estado, a frente cortada recebe 25 %, 3.000 km de mar sem o grafo.

Medida (`tests/supply_path.rs`, `wars_with_the_supply_path`, ignorado; 52 semanas a partir de
abril de 1925, o atacante no ataque):
- **URSS contra a Polônia:** as rotas dos dois lados levam tudo (1000 por mil); um milhão de homens
  em cada uma das três frentes soviéticas também recebe tudo (`more_men_ask_more_of_the_same_rails`).
  O resultado da guerra é igual com e sem a chave.
- **Itália contra a Etiópia:** com o exército italiano inteiro nas frentes que saem da Eritreia, a
  rota (mar e depois o transporte colonial) leva de 366 a 743 por mil; a Etiópia, sem exército em
  1925, não combate, e o resultado é igual.
- **Hungria contra a Tchecoslováquia:** a Hungria cai na primeira semana; igual.

**Calibração (fila de equilíbrio):** em 1925 a rota só morde no fim de rede fina (colônias) e na
frente cortada. A necessidade de 10 kg é a de um exército a pé; o motorizado pede mais, e a perna
de estrada da estação à frente, onde a logística de 1941 falhou, não entra (o estado é a unidade).
**Dependências:** a frota mercante e o bloqueio no trecho de mar (a perda extra que o desenho
prevê); a tela do gargalo.

#### O exército compra o transporte (FN1b, chave `army_transport`, desligada)

Com a chave, a `war` e a `supply_path`, o exército compra o transporte como qualquer comprador:
- **A encomenda:** em cada estado por onde as rotas passam, o que elas pedem ali (toneladas-
  quilômetro ÷ `tkm_per_transport_lot`), no máximo `requisition` da demanda dos outros
  compradores do estado. Fica no save (`GameWorld::army_transport`, versão 64) para a semana da
  economia seguinte.
- **Na economia:** a encomenda entra na demanda da região, onde o transporte se fecha estado a
  estado; os outros compradores do estado (as fábricas que pagam frete) recebem uma parte menor, e
  o Tesouro paga o que chegou ao preço do estado, como compra do Estado.
- **Na frente:** a capacidade do trecho é a encomenda vezes a parte da demanda que o estado
  atendeu na semana anterior; sem a chave, a parte do uso do estado da FN1.

Medida (`tests/army_transport.rs`, `wars_with_the_army_buying_transport`, ignorado; 52 semanas a
partir de abril de 1925, com `supply_path`, com e sem a chave):
- **URSS contra a Polônia:** o exército encomenda de 796 lotes por semana (abril de 1925) a 494
  (março de 1926) em 30 regiões: as rotas dos dois lados e as de um terceiro país na guerra. Nos
  estados onde a demanda já faltava, a parte atendida cai de 917 para 914 por mil e de 975 para
  968. O PIB soviético de 1925 (lido em 1926) fica em 270,07 bilhões contra 270,15, e o Tesouro
  termina com 15,31 bilhões contra 15,33. As baixas mudam pouco (244.430 contra 245.080
  soviéticas).
- **Itália contra a Etiópia:** de 69 a 257 lotes por semana até a Etiópia cair; num estado da
  Eritreia, a parte atendida cai de 884 para 867 por mil em abril, e em junho de 845 para 833 e de
  747 para 732.

A encomenda é pequena diante do transporte de um estado: com 10 kg por homem por dia e o estado
como unidade, o exército de 1925 pede pouco frete (ver a calibração acima).

#### A parte do frete como alavanca (IU1, decisão do dono de 2026-12-03)

O governo fixa a parte do frete de cada estado que o exército pode tomar
(`GameCommand::SetRequisition`, em `GameWorld::war_levers`, save 68), no lugar de `requisition`
(30 %). Vale para as rotas do país (o país que controla o estado); a IA segue a regra. Na janela
Guerra, "Frete do exército": regra ou fixado, em passos de 5 pontos. A frase do suprimento da
frente diz o gargalo em palavras ("o exército só pode tomar 30 % do frete do estado"), e o
"Transporte do exército" diz os lotes que as fábricas e os outros compradores perdem por semana
(print 402).

- **Medido** (`tests/army_transport.rs`, `the_government_fixes_the_share_of_the_transport`): a
  URSS contra a Polônia, até 4 de maio de 1925, encomenda 780,8 lotes na última semana pela regra
  e 672,1 com 1 %. Com 10 %, nada muda: as rotas soviéticas pedem menos que essa parte.

### Terreno e clima

Cada estado tem a sua mistura de terreno, montada por `war::state_terrain`:
- **cidade:** a população urbana de `population.ron` dividida pela densidade urbana de 1925 em
  `rules.ron` (22.000 hab/km², de Angel et al. 2010), sobre a área do estado;
- **montanha e pântano:** de `assets/map/terrain.ron`, gerado pelo `bf-mapgen terrain` a partir do
  ETOPO5 e do GLWD v2 (`map-pipeline.pt-BR.md`, "Terreno");
- **floresta:** de `land.ron`;
- **o resto:** pelos climas de Köppen, que `rules.ron` leva a aberto, selva, deserto ou ártico.

Cada parcela toma o que pede até onde sobrar, nessa ordem. O fator de defesa é a média dos fatores
das classes, pesada pela parcela de cada uma. Inverno multiplica o consumo e corta a velocidade
(`winter`).

O **rio grande na fronteira** do segmento soma à defesa: `river_defense` (30 %) vezes a parcela da
fronteira que corre ao longo do rio (`TerrainFile::river_share`). Só conta o rio na fronteira entre
estados; o rio dentro do estado espera a frente ter posição dentro dele. A **altitude média** de cada
estado também fica gravada (o Tibete passa de 5.000 m), para pesar no suprimento e na aviação
quando a guerra ligar.

### Frente e segmento: onde se manda e onde se luta

Dois níveis, para o jogador não comandar dezenas de pedaços de fronteira:

- **Segmento:** um par de estados vizinhos por terra em lados opostos. É onde rodam o passo de
  combate e o suprimento. Ninguém comanda segmento.
- **Frente:** toda a fronteira contínua em terra com um inimigo ou uma coalizão (os segmentos
  ligados entre si). É onde o jogador e a IA dão objetivo, postura, formações e prioridade de
  suprimento. Alemanha contra União Soviética é uma frente com dezenas de segmentos.

`war::allocate` reparte os elementos da frente entre os seus segmentos por uma regra só, com a
conta aberta:

> **peso do segmento** = extensão × (1 + poder inimigo do segmento ÷ poder inimigo médio da frente)
> × (1 + `objective_pull` se o segmento leva ao objetivo)

Cada segmento recebe primeiro o piso de `min_share` dos elementos (nenhum trecho fica vazio) e o
resto na proporção do peso. Os elementos são inteiros: a sobra do arredondamento vai, um a um, aos
maiores restos, com empate resolvido pela ordem do segmento, o que torna a repartição determinística
e estável: mesma frente, mesmo comando e mesmos números dão a mesma repartição de uma semana para
a outra (teste). A tela mostra, por segmento, a extensão, o poder inimigo, se puxa o objetivo, o
peso e os elementos recebidos.

### Doutrina: as gerações da guerra

Não confundir com a geração de um tipo de unidade (o equipamento de cada época, acima). Aqui,
geração é a doutrina do exército inteiro.

Decisão 1. O dono pediu a leitura de William Lind sobre as gerações da guerra moderna. Para ele,
a 2ª e a 3ª são as duas principais entre países: a 2ª, marcada pela conquista de território e
pelo avanço e recuo; a 3ª, pela ação independente das frações, com foco nos centros de gravidade.
Foram lidos:
- Lind, Nightengale, Schmitt, Sutton e Wilson, "The Changing Face of War: Into the Fourth
  Generation" (*Marine Corps Gazette*, out. 1989, pp. 22–26), inteiro;
- Lind, "Understanding Fourth Generation War" (2004), inteiro;
- Echevarria, *Fourth Generation War and Other Myths* (Strategic Studies Institute, 2005),
  inteiro;
- Lind, *Maneuver Warfare Handbook* (1985), só em parte: a prévia da editora e páginas da prévia
  do Google Books. Por isso, nas citações dele, "PT" é o código de página do Google.

O que as fontes dizem e o que o desenho tira:

- **2ª geração.** Resposta ao poder de fogo. As táticas de fogo e movimento são lineares, a defesa
  tenta parar toda penetração e o fogo indireto concentrado substitui a massa de homens: "a
  artilharia conquista, a infantaria ocupa" (Lind 1989, p. 23). Mais tarde Lind a descreve como
  doutrina francesa da 1ª Guerra em diante. Nela, o fogo é sincronizado pelo centro, numa
  "batalha conduzida", e prevalece a cultura da ordem: obediência acima da iniciativa (Lind 2004).
  **No jogo:** a frente se reparte pela extensão, pela ameaça e pelo objetivo (`allocate`) e anda
  segmento a segmento pela razão de poder (`land_step`). Ganha-se por atrito e território.
- **3ª geração.** Também é resposta ao poder de fogo, mas movida "sobretudo" por ideias: a
  Alemanha sabia que perderia uma guerra de material (Lind 1989, p. 23). O ataque se infiltra para
  contornar e fazer ruir as forças inimigas, em vez de cerrar e destruir; a defesa em profundidade
  convida a penetração para contra-atacar. Os conceitos estavam prontos no fim de 1918, e o tanque
  levou isso ao nível operacional (p. 23). O ataque busca a retaguarda e faz o inimigo ruir "de
  trás para a frente". A ordem diz o resultado, nunca o método (Auftragstaktik), e a iniciativa
  vale mais que a obediência (Lind 2004). O esforço principal (Schwerpunkt) é uma unidade, não um
  ponto no mapa, e fica onde o comandante acha que pode decidir. As "superfícies e brechas"
  orientam onde pô-lo: a unidade que acha a brecha passa por ela e puxa as outras (Lind 1985,
  PT49 e trechos da busca). **No jogo:** o jogador escolhe o centro de gravidade do inimigo
  (capital, região industrial, nó de transporte, o grosso do exército). A frente põe
  `focus_share` dos seus elementos livres no **segmento de foco**, que é o de menor poder inimigo
  por quilômetro entre os que levam ao objetivo, e só cobre os demais pela extensão
  (`allocate_front`). Onde a razão de poder, com a reserva do defensor somada, passa
  `breakthrough_ratio`, o segmento rompe (`breakthrough`): a exploração anda
  `exploitation_speed` vezes a velocidade de base, e os segmentos vizinhos ficam **contornados**,
  com o trecho de suprimento cortado (`interdiction` = 1, logo o termo de suprimento cai ao piso).
  É o "contornar e fazer ruir" com a conta aberta.
- **Como um exército passa de uma para a outra, e por que alguns não passam.** Para Lind a causa
  são ideias e cultura, não a técnica. A 3ª exigiu romper com a cultura da ordem: jogos de guerra
  em que o jovem oficial só resolvia o problema desobedecendo (Lind 2004), educação, jogos de
  guerra livres e tolerância ao erro (Lind 1985, PT61–PT69). Os obstáculos são a "burocracia, a
  política de promoção e o pensamento por fórmula" (PT73); com mentalidade de defeito zero, não há
  ordem por missão (PT25). O rádio aparece só como meio de comando (PT45), e a confiança pesa mais
  que o equipamento (PT37). **No jogo:** `readiness` soma termos nomeados:
  - educação dos oficiais (o peso maior);
  - treino;
  - experiência de guerra (a Alemanha de 1918 aprendeu derrotada pelo material);
  - motorização e rádio, que pesam menos porque, nas fontes, são meios e não causas.

  A **cultura da ordem** desconta: obediência acima da iniciativa, defeito zero, expurgo e
  controle político do corpo de oficiais. Com histerese: sobe a 650, cai abaixo de 450
  (`next_generation`). Um exército com tudo de técnica e expurgo no corpo de oficiais não chega à
  3ª.
- **Contra o determinismo da sequência.** Echevarria critica sobretudo a 4ª geração, mas também a
  ideia de que as gerações se substituem. As formas coexistem: o poder de fogo pesou tanto quanto
  a manobra na 2ª Guerra, na Coreia e no Vietnã. A Blitzkrieg não era doutrina oficial, e sim a
  continuação da guerra de movimento alemã dos anos 1890; o sucesso veio de planejamento, treino e
  liderança descentralizada (pp. 9–10, 14–15). Ele não contesta a descentralização como qualidade
  real. **No jogo:** a geração é traço institucional reversível, não degrau da árvore de
  tecnologia. O poder de fogo continua no termo de equipamento das duas gerações, e a 3ª não ganha
  bônus de combate, só outra regra de repartição e de ruptura.
- **Como uma enfrenta a outra.** A 2ª, que tenta parar toda penetração, é exatamente o que a
  infiltração explora (Lind 1989, p. 23). A França de 1940, que exigia certeza para decidir, ficou
  paralisada pelas sondagens alemãs (Lind 1985, PT17). Mas profundidade e reserva derrotam o
  atacante que só procura a brecha: a defesa elástica contra-ataca antes que ele se consolide
  (PT21; Lind 2004), e a brecha pode ser armadilha, o "saco de fogo" soviético. **No jogo:** a
  2ª reparte pelo poder inimigo da semana anterior e reage com uma semana de atraso à
  concentração. A reserva do defensor entra na razão de ruptura, e frente contínua em terreno
  preparado (terreno e fortificação já estão no poder do defensor) com reserva não rompe.
- **Regras nossas, sem fonte nas leituras.** Nenhum texto lido trata o combustível como freio da
  Blitzkrieg. Mesmo assim, a degradação da 3ª para a 2ª sem rádio ou sem combustível
  (`effective_generation`, abaixo de `radio_min` ou `fuel_min`) é regra do desenho: sem
  comunicação a ação por intenção se desfaz, e sem combustível não há exploração.
- **4ª geração**, que o dono não pôs entre as principais: fica onde estava, no tipo `irregular`
  e no movimento com território.

Testes (`war::doctrine`):
- a prontidão soma as causas, e a cultura da ordem a segura;
- a 3ª sem rádio ou sem combustível luta como a 2ª e não rompe;
- uma reserva atrás de frente preparada impede a ruptura;
- infantaria a pé não explora;
- a 2ª com o mesmo poder só empurra a linha;
- a 3ª concentra na brecha rumo ao objetivo, e a 2ª, onde está o inimigo;
- a repartição fica igual de uma semana para a outra.

### Passo de combate em terra

`war::land_step` resolve uma semana de combate num segmento. Para cada lado:

> **poder** = homens × fogo por homem × treino × suprimento × terreno × ar

| Termo | Conta |
|---|---|
| Número | homens presentes (milhares) |
| Equipamento | fogo por homem do equipamento que a unidade de fato tem, relativo ao da infantaria de referência |
| Treino | `training_floor` + (1 − piso) × treino |
| Suprimento | `supply_floor` + (1 − piso) × preenchimento da munição: sem munição sobra a baioneta |
| Terreno | quem defende multiplica pelo fator de defesa do terreno e pela fortificação; quem ataca multiplica pelo fator da sua classe de mobilidade no terreno (o blindado no pântano perde) |
| Ar | 1 − `air_weight` × (1 − superioridade aérea do lado) |

As perdas de cada lado são uma taxa sobre o próprio efetivo:
`land_lethality` × 2 × (parcela do poder que é do inimigo) × (1 − proteção própria). Com poderes
iguais, cada lado perde `land_lethality` (1,5 % por semana em `rules.ron`); contra um inimigo que
tem todo o poder, o dobro; nunca mais que o efetivo. A taxa não cresce com o equipamento caro: dois
exércitos de 2025 se desgastam no mesmo ritmo que dois de 1925, e quem tem mais equipamento ganha
pela parcela do poder, não pelo número absoluto. O exército sem saída se desfaz pelo avanço da
frente (cerco, na fatia que ligar a guerra), não pela taxa. Se o poder de quem ataca passa o de quem defende, a frente anda
`velocidade × (1 − poder do defensor ÷ poder do atacante)` quilômetros na semana. O resultado volta
com a decomposição: cada termo dos dois lados e a razão entre eles, que multiplicadas dão a razão
de poder ("número 1,8×, equipamento 0,9×, suprimento 0,6×, terreno 0,7×: a ofensiva para").

### Passo de combate no mar

`war::naval_step` resolve um encontro numa zona marítima. Cada lado soma, por grupo de navios:
canhão e torpedo contra os navios de superfície do outro; antissubmarino contra os submarinos do
outro; aviões a bordo contra a superfície, menos a antiaérea do alvo. Como em terra, cada frota
perde `naval_lethality` da sua tonelagem de superfície por semana com golpes iguais e até o dobro
com todos do outro lado; os submarinos perdem pela parcela do antissubmarino do outro sobre os
próprios torpedos. O dano, em toneladas, se divide entre os grupos alvo pela parcela de tonelagem; afunda `dano ÷ tonelagem do navio` navios
inteiros, e o resto fica como avaria. Treino e combustível multiplicam como em terra. A
decomposição mostra canhão, torpedo, ar, antissubmarino, treino, suprimento e número.

Bloqueio e comboio usam o mesmo passo: o bloqueio é a perda extra do trecho marítimo no
suprimento e no comércio, proporcional ao poder de interdição (submarino, superfície, ar de
patrulha) sobre o de escolta. Desembarque é transporte com carga de tropa, que chega com o que
sobrou do passo e luta em terra com o fator de terreno `amphibious`.

### Passo de combate no ar

`war::air_step` disputa uma zona (a de uma frente ou a de um estado bombardeado): a superioridade
de um lado é o seu poder ar-ar sobre a soma dos dois. Cada lado perde `air_lethality` dos seus aviões
com superioridade igual e até o dobro sem ela, divididos entre os grupos pela quantidade, por maior
resto. O que sobra de ataque ao solo e de
bombardeio estratégico, vezes a superioridade, vira golpe: ataque ao solo soma ao fogo da frente;
bombardeio estratégico tira capacidade (fábricas, ferrovia, usina) do estado alvo; ataque naval
entra no passo do mar. A superioridade alimenta o termo "ar" dos outros dois.

### Perdas que voltam para o mundo

- **Demografia:** mortos saem da pirâmide na faixa de serviço; feridos voltam à força de trabalho
  com uma parte inválida (`invalid_share`). Civis morrem de bombardeio, fome por bloqueio e
  ocupação. Tudo por idade, quando a pirâmide existir (PR #54).
- **Economia:** equipamento perdido tem de ser fabricado de novo; o bombardeio e a frente que passa
  destroem níveis de edifício e capacidade de transporte do estado (devastação), que a fila de
  obras reconstrói.
- **Ocupação:** o estado ocupado produz para o ocupante com a eficiência da resistência; a
  resistência nasce como movimento (`politics.pt-BR.md`) e vira guerrilha com território
  (`irregular`).

### A conta da guerra

Decisão 7, pedida pelo dono com o capítulo II de *A Arte da Guerra* (Sun Tzu, trad. Lionel Giles,
1910, domínio público, "Waging War",
<https://en.wikisource.org/wiki/The_Art_of_War_(Giles)/Waging_War>). Dali vêm as ideias, não o
texto:
- o exército custa todo dia, em casa e na frente (II.1);
- a campanha longa esgota o Estado e convida terceiros a aproveitar a fraqueza (II.2–4);
- nenhum país ganhou com guerra prolongada (II.6);
- abastecer de longe empobrece o povo (II.10);
- o exército perto encarece tudo (II.11–12);
- uma parte grande da renda das famílias e da receita do Estado vai para repor o que a guerra
  gasta (II.13–14);
- o que se toma do inimigo vale muitas vezes o que se traz de casa (II.15).

O custo é personagem do desenho. `war::WarLedger` soma, semana a semana e desde o começo da guerra:

| Linha | O que soma | De onde vem |
|---|---|---|
| Gente | soldados mortos **por faixa de idade**, inválidos, civis mortos | passos de combate, bombardeio, bloqueio, ocupação |
| Bens | valor do que as forças consumiram (comida, combustível, munição, manutenção) e do equipamento perdido | `upkeep`, perdas dos passos |
| Dinheiro e dívida | gasto de guerra do Estado e a dívida nova que o pagou | orçamento e títulos (3c) |
| Produção que deixou de existir | trabalho dos mobilizados, fábricas destruídas ou ocupadas, comércio cortado | economia |
| Preços | índice de preços desde o começo da guerra | mercado |

A conta alimenta a exaustão por dois termos novos, **gasto** (gasto acumulado sobre um ano de
produção) e **preços** (alta desde o começo da guerra). Os dois crescem com as semanas mesmo sem
nenhuma derrota: a guerra longa dói também em quem está ganhando. Teste:
`ledger::a_long_war_exhausts_even_without_defeat` (seis anos sem perdas e sem ocupação; a exaustão
sobe todo ano).

## Arma nuclear: dissuasão medida

Decisão 4. O dono concordou e pediu que a dissuasão se apoie nos trabalhos sobre a diplomacia dos
mísseis. Foram lidos:
- Wohlstetter, "The Delicate Balance of Terror" (RAND P-1472, 1958), inteiro;
- Brodie, "Implications for Military Policy", capítulo dele em *The Absolute Weapon* (1946), na
  reimpressão autorizada da *Air Force Magazine*;
- Brodie, *Strategy in the Missile Age* (RAND R-335, 1959): o resumo e o capítulo 8, "The Anatomy
  of Deterrence";
- três trabalhos de Schelling na RAND: "The Reciprocal Fear of Surprise Attack" (P-1342, 1958),
  "Randomization of Threats and Promises" (P-1716, 1959) e "Nuclear Weapons and Limited War"
  (RM-2510, 1959);
- Kahn, *The Nature and Feasibility of War and Deterrence* (RAND P-1888-RC, 1960), e os degraus 1
  a 9 da escada de *On Escalation* (1965), na reprodução de Beal, *Phases of a Crisis* (ONR/ARPA,
  1975, DTIC AD-A005354);
- os tratados nas páginas do Departamento de Estado americano (arquivo 2009–2017).

Ficaram sem ler, porque só existem em empréstimo digital: *The Strategy of Conflict* (1960) e
*Arms and Influence* (1966) de Schelling, e o *On Escalation* inteiro. Por isso compelência,
brinkmanship nos termos dele e os 44 degraus de Kahn não estão citados aqui; entram quando houver
leitura.

O que o desenho tira deles:

- **Dissuasão é o que sobra depois do primeiro golpe, não o que se tem.** Ter a arma não basta.
  Wohlstetter lista os obstáculos que a retaliação precisa vencer, todos eles: sobreviver ao
  ataque, decidir e transmitir a ordem, alcançar o território inimigo, atravessar as defesas e
  destruir o alvo (P-1472, "The Quantitative Nature of the Problem"). Brodie diz o mesmo: o que
  conta é o tamanho a que o inimigo acha que pode reduzir a força por surpresa (R-335, pp.
  281–283). `war::second_strike` faz essa conta obstáculo a obstáculo, por base:
  - silo endurecido: sempre alvo, difícil de matar;
  - submarino: a salvo no mar, alvo mole no porto;
  - bombardeiro: a salvo só na fração em alerta, e ainda precisa atravessar a defesa aérea;
  - lançador móvel: a salvo quando disperso.

  Depois vêm o alcance, a penetração da defesa antimíssil e o comando que sobrevive para dar a
  ordem. Tudo em valor esperado, sem sorteio.
- **Diversificar a base** multiplica a incerteza do atacante (Brodie, R-335, pp. 285–286): com
  várias bases, os golpes do atacante se dividem pelos alvos expostos.
- **Estabilidade, não simetria.** O equilíbrio é estável quando nenhum lado, golpeando primeiro,
  destrói a capacidade do outro de responder (Brodie citando Schelling, R-335, pp. 302–304).
  `war::deterrence` mede o segundo golpe de cada lado contra o dano que o outro tem por
  inaceitável. Daí sai se a dissuasão é mútua, de um lado só ou de nenhum, e quem ganha por golpear
  primeiro (`first_strike_incentive`). A paridade em números não entra.
- **Defesa antimíssil desestabiliza.** Ela reduz o segundo golpe do outro lado. O Tratado ABM
  limitou a defesa justamente para deixar de pé a capacidade de penetração da retaliação de cada
  um (narrativa do Departamento de Estado). Teste:
  `missile_defense_can_break_the_other_sides_second_strike`.
- **Contraforça contra contravalor.** Golpear as bases inimigas perde valor no segundo golpe,
  porque elas já estarão vazias. Golpear cidades dissuade mais antes da guerra, mas executar essa
  ameaça queima o que resta para barganhar (Brodie, R-335, pp. 288–294). O primeiro golpe é
  contraforça (`second_strike`); o contravalor é `countervalue_share` sobre os alvos que o mapa
  conta. A reserva retida fica para a fatia de uso.
- **A ameaça que deixa algo ao acaso.** Schelling mostra que a ameaça pode carregar um risco real
  de se cumprir sem que ninguém queira (P-1716, pp. 8–10). Mostra também que a linha
  nuclear/não nuclear é arbitrária mas útil, que o primeiro uso abre precedente e que nenhum dos
  lados destrói essa linha facilmente (RM-2510, pp. 1–12). No jogo isso vira
  `escalation_risk_per_week`: o custo esperado que uma guerra direta entre duas potências com
  segundo golpe garantido carrega por semana. A decisão pesa esse custo; ninguém o sorteia. O
  primeiro uso na partida rebaixa de vez o limiar de todas as guerras seguintes (fatia de uso).
- **A escada.** Kahn separa a subcrise (gestos e declarações) da crise tradicional (endurecimento,
  demonstração de força, mobilização, assédio e confronto). Entre as duas fica o limiar "não
  balançar o barco"; acima da crise, o limiar "a guerra nuclear é impensável" (Beal 1975,
  reproduzindo Kahn 1965). Os nossos degraus de `history-rails` cabem aí: tensão e rivalidade na
  subcrise, corrida armamentista e crise na crise tradicional. Acima vêm `War`,
  `NuclearCoercion` e `NuclearUse`. `war::escalation_limits` diz até que degrau cada lado pode
  subir contra o outro:

| Situação | Quem tem segundo golpe | Teto de cada um | Risco por semana de guerra direta |
|---|---|---|---|
| Ninguém armado | — | guerra | 0 |
| Só A tem segundo golpe | só A | A: até o uso; B: crise | `escalation_risk_per_week` se B também tem a arma; 0 se não |
| Dissuasão mútua | A e B | guerra, com risco; a coerção não tem crédito | `escalation_risk_per_week` |
| Um armado sem segundo golpe, outro desarmado | ninguém | A: coerção; B: guerra | 0 |

  Kahn lembra o motivo de medir e não supor: quem acredita sozinho na destruição mútua automática
  se expõe a "Munique" (P-1888-RC, pp. 1–3).
- **A capacidade de mobilizar também dissuade:** a provocação dispara o rearmamento do outro lado
  (Kahn, P-1888-RC, pp. 35–38). Entra na hostilidade como corrida armamentista.
- **Controle de armas** é tratado da fase 4 com **modo de verificação**. Meios técnicos nacionais
  só veem o que é observável (silos, submarinos) e pedem regra de contagem. Inspeção no local vê
  ogivas e móveis, ao custo de se expor. Salvaguardas da AIEA servem para os não nucleares.
  Schelling defende que o acordo mire o desenho observável das forças, não regras de alerta que
  ninguém vê (P-1342, pp. 25–27). Pedido à fase 4: um campo de verificação no `Treaty`. Os tratados
  entram como fatos datados de referência, não como roteiro:

| Tratado | Assinado | Em vigor | Limita | Verificação |
|---|---|---|---|---|
| Proibição parcial de testes | 1963-08-05 | 1963-10-10 | testes na atmosfera, no espaço e debaixo d'água | nenhuma no tratado; só a detecção nacional |
| TNP | 1968-07-01 | 1970-03-05 | transferência e aquisição de armas por não nucleares | salvaguardas da AIEA (art. III) |
| SALT I (acordo interino) | 1972-05-26 | 1972-10-03 | congela lançadores de ICBM; teto de SLBM | meios técnicos nacionais; comissão consultiva |
| ABM | 1972-05-26 | 1972-10-03 | dois sítios de defesa antimíssil (um, pelo protocolo de 1974), 100 interceptadores cada | meios técnicos nacionais |
| SALT II | 1979-06-18 | nunca ratificado | 2.400 vetores, depois 2.250; tetos para MIRV | meios técnicos nacionais, regras de contagem |
| INF | 1987-12-08 | 1988-06-01 | elimina os mísseis de solo de 500 a 5.500 km | inspeção no local por 13 anos, monitoramento contínuo |
| START I | 1991-07-31 | 1994-12-05 (fonte secundária) | 1.600 vetores, 6.000 ogivas atribuídas | inspeções no local de vários tipos, telemetria |
| New START | 2010-04-08 | 2011-02-05 | 700 vetores, 1.550 ogivas, 800 lançadores | 18 inspeções no local por ano |

Fontes dos tratados: páginas do Departamento de Estado americano, arquivo 2009–2017. O texto e o
artigo de cada tratado estão em `https://2009-2017.state.gov/t/isn/4797.htm` (LTBT),
`/t/isn/trty/16281.htm` (TNP), `/t/isn/4795.htm` (SALT I), `/t/avc/trty/101888.htm` (ABM),
`/t/isn/5195.htm` (SALT II), `/t/avc/trty/102360.htm` (INF), `/documents/organization/27360.pdf`
(START I) e `/t/avc/newstart/index.htm` (New START). A entrada em vigor do START I vem da Arms
Control Association.

Teste da regra da casa: `deterrence_is_mutual_only_with_secure_second_strikes`. Bombardeiros sem
alerta não dão segundo golpe; com alerta, dão. Trocar os lados troca o resultado.

## Arma nuclear na escada de crise (fases 4 e 5): decidida, com os passos 1 e 2 feitos

O que segue foi combinado com o orquestrador em 2026-11-19. Só o passo 1 (a ponte e o painel,
leitura) está no código. O resto espera as respostas do dono (N1 a N9).

### O que o código tinha e o que falta
- **Árvore (`technologies.ron`), toda com `state_buyer`:** fissão (1938/1944), enriquecimento
  (1944/1945, o bem `nuclear_fuel` e a usina `nuclear_fuel_plant`), bomba atômica (1945),
  termonuclear (1952/1954), míssil balístico (1957/1959), submarino nuclear e defesa antimíssil.
- **Tipos:** `nuclear_warhead` (um núcleo de `weapon_cores` na fissão, 0,73 na termonuclear; ver "A
fatia do físsil"), `ballistic_missile`,
  `missile_submarine`, `missile_defense` e o `strategic_bomber`. As forças de 1925 não têm nenhum.
- **`war::nuclear`:** puro, testado e, até aqui, chamado por ninguém. Faz o segundo golpe por base,
  a dissuasão e o teto de cada lado na escada.
- **A crise do #157:** exigência, prazo, recusa, declaração. A resposta é pela W3, sem ler a arma.
- **Faltava ou falta:**
  - a ponte formações → `NuclearSide`: **feita** (`war::balance`);
  - o painel: **feito**;
  - o programa;
  - o teste e a doutrina;
  - o degrau na crise;
  - o uso e as consequências;
  - os comandos do jogador.
  A escada de hostilidade (tensão, rivalidade, corrida) só existe em `history-rails.pt-BR.md`.

### Passo 1, feito: a ponte e o painel "Balanço de dissuasão"
`war::balance::balance(mil, world, a, b, viewer)` monta os dois lados:
- As ogivas vão aos lançadores: submarinos primeiro (os que mais sobrevivem), depois mísseis,
  depois bombardeiros. Cada lançador recebe até o que carrega (`warheads_per_submarine` 16,
  `_missile` 1, `_bomber` 2). Sem lançador, a ogiva não conta.
- Os submarinos têm metade no mar (`submarine_alert` 500); os bombardeiros, nenhum em alerta até
  a doutrina.
- Defesa: `missile_defense` × 100 interceptores × 50% sobre o que chega.
- Comando: 90% sobrevive.
- Alcance: com a chave `launcher_range` (FN3), só contam os lançadores que chegam à capital do
  outro lado; desligada, todo lançador alcança. Ver "Alcance dos lançadores" logo abaixo.
- **Dano inaceitável:** 25% da população, a 185 mil mortos por ogiva de 1 Mt equivalente.
  - Fonte: Enthoven e Smith, *How Much Is Enough?* (1971), a destruição assegurada de McNamara,
    com 400 megatons equivalentes para cerca de um quarto a um terço dos soviéticos.
- **N3 (aberta, já no valor recomendado):** um arsenal não testado conta `opaque_weight` (500‰)
  para quem lê; o próprio conta inteiro. Como ainda não há teste no jogo, todo arsenal alheio é
  opaco.
- **N9 (aberta, já no valor recomendado):** com `umbrella`, os protetores que uma cláusula de
  defesa chamaria (`third::who_would_join`) somam os arsenais ao lado protegido.
- O painel aparece na tela da crise e na janela "Guerra". Mostra, para cada lado:
  - as ogivas como o jogador as lê;
  - o guarda-chuva;
  - quanto ainda entrega depois do primeiro golpe, contra o que o outro tem por inaceitável;
  - se o segundo golpe é garantido e se há incentivo ao primeiro golpe;
  - o teto na escada;
  - e, para o par, o risco por semana de guerra direta quando a dissuasão é mútua.
- É só leitura: o hash não muda.
- Testes (`war_nuclear_balance.rs`, `bf-client/tests/nuclear_panel.rs`):
  - sem ogiva, sem balanço;
  - dissuasão de um lado só, com os tetos uso e crise, e a leitura opaca do outro lado;
  - bombardeiros no chão não dão segundo golpe, e os submarinos no mar dão;
  - dissuasão mútua com o risco;
  - o guarda-chuva da França sobre a Tchecoslováquia pelos tratados de 1925.

### Alcance dos lançadores (FN3), atrás da chave `launcher_range`, desligada
`war::range` põe no mapa o alcance de cada lançador, por tipo e geração
(`data/military/rules.ron`, `launcher_range`). Valores de projeto, do tipo que abre cada geração,
a conferir:

| Lançador | Geração | Alcance | Referência |
|---|---|---|---|
| Bombardeiro estratégico | base | 2.600 km | raio de combate do B-29 |
| | `jet_engine` | 7.200 km | raio do B-52 (o B-47 de 1951 tinha metade; com reabastecimento, mais) |
| | `cruise_missile`, `stealth_aircraft` | 9.600 km | o do B-52 mais os 2.400 km do AGM-86B |
| Míssil balístico | base | 10.000 km | Atlas D, 1959 (o R-7 de 1957 chegava a 8.000) |
| | `hypersonic_glide_vehicle` | qualquer lugar | |
| Submarino lançador | base | 2.200 km da costa | Polaris A1, 1960 |

- **De onde sai:**
  - o bombardeiro e o míssil saem dos estados do país (colônias inclusive) e dos estados onde um
    acordo em vigor lhe dá base (`ClauseKind::Base`);
  - o submarino sai do mar: alcança o alvo se o centro do alvo estiver a até o alcance do centro
    de algum estado com porto em mar aberto. Portos do Cáspio não contam.
- **O alvo** é o estado da capital do outro lado.
- **No equilíbrio** (`war::balance`), as ogivas vão primeiro aos lançadores que alcançam. `reach`
  é a parte dos lançadores armados que chega.
- **No uso** (`nuclear_use::deliverable_on`), lança-se só o que alcança. O painel continua
  mostrando tudo o que o país tem.
- **A conta**, para o resultado não depender de máquina:
  - na carga, em ponto flutuante como as outras distâncias do mapa, saem o vetor unitário de
    cada estado e o cosseno do ângulo de cada alcance;
  - a cada semana, a conta é só produto escalar de inteiros.
- **O que a chave muda:**
  - o B-29 não chega a Moscou saindo da América; com uma base na Polônia, chega;
  - o B-52 chega;
  - o Polaris A1 cobre todo o mapa. O estado mais longe de um porto em mar aberto fica a 1.928 km.
- **Lacunas:**
  - não há geração do míssil de submarino (Polaris A3 com 4.600 km em 1964, Trident II com
    7.400 a 12.000);
  - não há reabastecimento em voo;
  - o alvo é só a capital: as outras cidades do alvo (`war::target`) não pesam no alcance.
- **Na tela** (prints 433 e 434; `tests/nuclear_reach_layout.rs`):
  - no "Balanço de dissuasão" da crise e da guerra, cada lado diz, por tipo de lançador, quantos
    dos armados chegam à capital do outro ("Até Moscou, a capital da União Soviética:
    bombardeiros: 300 de 300 armados chegam"). A linha fica em destaque quando nem todos chegam;
  - embaixo, de onde saem: do próprio território ou também de bases no exterior, com os países
    que as cedem, as do lado e as dos protetores (no caso de teste, as bases americanas em Cuba e
    na Polônia, do lado da Polônia);
  - com a chave desligada, as linhas não aparecem: todo lançador alcança.

### Passo 2, feito: o programa e o estoque (N1, N2)
`war::programme`, atrás de `war`; o estado é `WarState::nuclear` (save 37). O comando é
`GameCommand::NuclearProgramme`, e a tela é a seção "Programa nuclear" da aba Forças, com entrada
nas Agendas.

**Funcionamento:**
- **O programa:** o governo fixa uma parcela do PIB por ano, em passos de 0,1%, até 2%. O dinheiro
  é gasto toda semana, por fora do teto militar (`econ::week` soma as compras do programa às do
  Estado).
- **Pesquisa:** até a bomba, o dinheiro compra os bens de um laboratório. A cada mês, o que o
  mercado entregou é creditado à primeira tecnologia da cadeia ainda por entender ou prototipar
  (fissão, enriquecimento, bomba, termonuclear), a `dollars_per_cost` (8 milhões) por ponto de
  custo, com a mesma penalidade por estar à frente da história.
  - A calibração é relativa ao PIB: o Projeto Manhattan custou cerca de 2 bilhões de dólares de
    1945 em 1942–45 (Hewlett e Anderson, *The New World*, 1962), uns 0,4% do PIB americano por
    ano durante três anos, para cerca de 1.800 pontos da cadeia.
  - Do protótipo à indústria, o programa é o comprador da cadeia (`buyer` 1.500).
- **Usinas:** com o enriquecimento industrial, o programa pede um nível da usina de enriquecimento
  no estado metropolitano mais populoso. Pede outro quando o mercado entrega menos de 90% do
  material físsil pedido, um pedido a cada 26 semanas. A fila de obras a constrói, paga pelo
  Tesouro. O investimento aceita esse pedido do Estado.
- **Ogivas:** com a bomba construível, três quartos do dinheiro mantêm uma encomenda A2 de
  ogivas, uma a uma, comprando o equipamento fora do teto. O material físsil vem do mesmo
  mercado das usinas elétricas.
- **N2:** as armas (bomba e termonuclear) são imitadas à metade do ritmo usual. A partilha entre
  aliados por cláusula espera a cláusula dos tratados.

**Conferência do ritmo**, por rodada (`the_pace_from_1940`, `#[ignore]`), com a ogiva de 60 "kg
enriched", antes do #261 e em lotes de 10. EUA, Alemanha e Reino Unido começam o programa em 1940
com 0,4% do PIB. A conferência com a ogiva de 3.600 está em "O custo da ogiva em minério":

| País | Bomba industrial | Primeiro lote de ogivas | Estoque em 1955 |
|---|---|---|---|
| EUA | 1943 (3 anos) | 1954 | 250 |
| Reino Unido | 1946 | 1946 | 10 |
| Alemanha | 1947 | 1948 | 10 |

- **A pesquisa está no ritmo:** a primeira bomba sai em 3 a 7 anos com base industrial.
- **O estoque não cresce:** fica preso no material físsil. A usina pedida é construída e fecha sem
  insumo. O preço da eletricidade não muda (±0,5%), porque nenhuma usina de enriquecimento chega a
  rodar.
- O achado tem duas partes, registradas separadas e sem forçar:
  1. **Escala do insumo: a ogiva, não a usina.** O `buildings.ron` dá as quantidades por nível
     **por ano**.
     - Um nível de `nuclear_fuel_plant` por difusão gasosa pede 200 t de U3O8 por ano e produz
       34 t de "kg enriched", com a razão de cerca de 6 do urânio pouco enriquecido de reator.
     - Em 1925, a extração mundial é de uns 65 t (Shinkolobwe, Jáchymov, Urgeiriça), e nenhuma
       mina nova abre pela demanda: a usina fecha sem insumo.
     - O descompasso de dado está na ogiva. Ela pede 60 "kg enriched" (~360 kg de minério),
       enquanto um núcleo de Little Boy (64 kg a 80%) exigiu de 12 a 24 t de urânio natural.
     - Números de Oak Ridge em 1945, em Hewlett e Anderson, *The New World* (1962):
       - cerca de 6.000 t de óxido em estoque no fim de 1944 (pp. 291–292);
       - 250 t de óxido por ano para cada 1 kg de U-235 por dia (p. 65);
       - US$ 300,6 milhões em Y-12 e 458,3 milhões em K-25 (p. 723).
     - Também: cerca de 10 kg por mês de urânio altamente enriquecido em meados de 1945
       (Wellerstein, 2025, a partir do *Manhattan District History*).
     - A correção da ogiva vai num PR de dados separado.
  2. **Descoberta com data marcada.** Os depósitos de urânio do mapa só "existem" a partir do ano
     da descoberta histórica, quase todos depois de 1946. Isso é história forçada: na vida real, a
     prospecção respondeu em poucos anos à procura (Colorado, Eldorado, Congo ampliado).
  - As duas são lacunas de funcionalidade do thread da economia: mineração e descoberta que
    respondem ao preço e à compra do Estado.

### A fatia do físsil (U1 a U4, o dono, 2026-11-19)
**Decisões:**
- **U1:** o programa compra o seu minério.
  - O capital do Estado abre mina em depósito conhecido: em casa e na colônia.
  - No exterior, abre pelo `foreign_capital`, quando o capital entre países for ligado. O minério
    vem então pelo comércio, sujeito a embargo e bloqueio.
- **U2:** um bem só de material físsil de arma, contado em núcleos, com dois métodos de
  produção: alto enriquecimento, e reator de produção mais reprocessamento.
  - Não há bem `plutonium` nem escolha de rota na tela.
  - O `nuclear_fuel` volta a ser só de energia, com a razão dele (~6 kg de U3O8 por kg).
- **U3:** cada geração da arma gasta menos material e tem mais potência.
- **U4:** o rádio é o bem que puxa a mina antes da bomba, e o minério que o mercado não compra fica
  em estoque.
  - O dono observou que o enriquecimento para reator e o para arma são processos distintos, com
    razões e perdas diferentes; U2 os separa.

**Passo 1, feito: o núcleo, os dois métodos, as gerações e a potência.**
- **O bem `weapon_cores`:** um núcleo de fissão. Vem da usina `weapon_core_plant`, que tem dois
  métodos. Cada nível é uma usina da época:
  - **Alto enriquecimento (com o enriquecimento de urânio):** um nível é o Oak Ridge de 1945.
    - Cerca de 10 kg por mês de urânio a ~80% (Wellerstein, 2025, a partir do *Manhattan District
      History*): 1,875 núcleos de Little Boy, de 64,15 kg, por ano (Sublette, *Nuclear Weapons
      FAQ*, §8.1.3).
    - Cada kg a 80% pede 194 kg de urânio natural, com rejeito de 0,3% (**conta minha** pelo
      balanço de massa; a 93%, 230 kg e 200 SWU, IPFM 2006, p. 23). São 27,5 t de U3O8 por ano.
    - Cerca de 270 MW médios de eletricidade (Reed, APS 2015, a partir de Jones, p. 391).
  - **Reator de produção (tecnologia nova, 1942/1944):** um nível é o Hanford B.
    - 250 MW térmicos (OSTI), ~0,9 g de Pu por MWd (IPFM 2006, p. 27): 82 kg por ano, ou 13,35
      núcleos de Fat Man de 6,15 kg (Sublette, §8.1.1.1).
    - ~0,9 kg de Pu por t de urânio natural: 107,6 t de U3O8 por ano (**conta minha**).
    - A eletricidade e os químicos são **estimativa**.
  - **Minério por núcleo:** 14,7 t de U3O8 pelo enriquecimento e 8,1 t pelo reator.
    `tests/warhead_cost.rs` confere as duas faixas.
  - **A unidade (corrigida depois do #333):** os números acima são o que uma usina fez por ano
    nos EUA de 1945. As quantidades de um método valem na produtividade 1, e a produtividade
    americana de 1945 é 7,25, medida no tick. Por isso o dado é cada número ÷ 7,25, insumos e
    produto juntos: 0,2586 e 1,841 núcleos por nível-ano (**conta minha**).
    - Antes, um nível dos EUA de 1945 tinha capacidade de cerca de 13,6 e 97 núcleos por ano.
    - O minério por núcleo não muda. A semana arredonda o dado a 1/1000: o reator fica em 1,82
      núcleo por nível-ano, 1,1% abaixo.
    - Conferência de 1940, EUA a 0,4% do PIB, com a montagem do #333:

      | Fim do ano | 1944 | 1945 | 1946 | 1947 | 1950 | 1955 |
      |---|---|---|---|---|---|---|
      | antes desta correção | 4 | 8 | 16 | 26 | 60 | 136 |
      | depois | 2 | 6 | 13 | 21 | 49 | 114 |
      | real | 0 | 2 | 9 | 13 | ~300 | ~2.400 |

      - A usina de núcleos chega a 3 níveis em 1945, 5 em 1947, 8 em 1950 e 12 em 1955.
      - A Alemanha fica com 10 e 42 ogivas em 1950 e 1955; o Reino Unido, com 17 e 70.
      - Com `war` desligada, o hash de 10 anos é o do #333 e a série de 101 anos fica idêntica.
- **A usina do programa:** o programa pede `weapon_core_plant`. A obra escolhe o último método que
  o país conhece, o reator quando o conhece. Na prática é o mais barato; não há comparação
  explícita de custo (**leitura minha**).
- **O preço-base do núcleo:** 300 milhões (**estimativa**). Fica acima do que o Oak Ridge de 1945
  gasta num núcleo a preços-base, cerca de 254 milhões, quase tudo eletricidade. O mercado
  corrige.
- **A ogiva (U3):** a de fissão pede 1 núcleo e tem 21 kt (Fat Man; Little Boy 15 kt). A
  termonuclear pede 0,73 núcleo, um primário de ~4,5 kg de Pu (Sublette, §4.3.1), e tem 1,4 Mt.
  - O 1,4 Mt é o meio do Mk-15 (1,69 Mt), do Mk-28 (1,1 a 1,45 Mt) e do W-49 (1,44 Mt), pela lista
    de armas de Sublette.
  - As bombas reforçadas do começo dos anos 1950 (Mk-6) ficam de fora: não há massa publicada.
- **A potência (U3):** cada ogiva vale `Y^(2/3)` megatons equivalentes (`Spec::emt_mille`, em
  inteiro).
  - Fonte da escala: a distância de uma mesma sobrepressão cresce com `W^(1/3)` (Glasstone e
    Dolan, 1977, §3.61–3.62); a área com `W^(2/3)` é **conta minha**.
  - É a "potência equivalente em megatons" da OTA (1979, p. 45).
  - 21 kt valem 0,076 e 1,4 Mt valem 1,25.
  - A variante linear fica só como contraste. Ela erra Hiroshima e Nagasaki ainda mais que a
    `Y^(2/3)`; as duas erram, pela densidade, que é o passo seguinte.
- **Os mortos por megaton equivalente:** `killed_per_warhead` passa a 370.000, reancorado. Os 100
  primeiros megatons equivalentes matariam cerca de 37 milhões de soviéticos (Enthoven e Smith,
  1971, p. 207, citados no FRUS 1964–68, vol. X, doc. 102).
  - Os 100 seguintes rendem menos: 21% em 200 contra 15% em 100. A regra fixa não vê esse
    retorno decrescente.
  - A densidade do alvo, passo seguinte, é que o traz, junto com Hiroshima e Nagasaki.
- **O balanço:** o dano inaceitável é contado em ogivas da potência média do outro lado.
  - Os testes de dissuasão passaram a armar com ogivas termonucleares.
  - A conferência de 1962 arma com termonucleares e a de 1950 com fissão.

**O lucro da empresa do Estado saía do fundo** (chave `state_firm_profit_once`, desligada).
- **O defeito:** o lucro da usina de núcleos e da montagem ia ao Tesouro e era descontado também do fundo de investimento, que
  nunca o recebeu. Com prejuízo, o fundo ganhava. Vale também para a fábrica do Estado (`state_industry`).
- **O tamanho, medido no `rd1` em 101 anos (uma rodada, chave desligada):** por ano, 0,14% do PIB do Japão em 1950 e 0,50% em 2025;
  na China, 0,52% em 2025. Antes de outubro de 1941 é zero.
- **A regra:** o fundo só entrega ao Tesouro a parte que a lei de propriedade manda. Imposto e receita do Estado não mudam.
- **Teste:** `a_state_firms_profit_does_not_leave_the_fund`.

**Passo 2, feito: o programa abre as suas minas (U1).**
- **A regra:**
  - Com usinas de núcleos e o mercado entregando menos de `mine_shortage` (90%) do minério que elas pedem, o programa pede um nível de `uranium_mine`.
  - O pedido usa a fila de obras do Estado, como a usina, e é um de cada vez (`plant_weeks`).
  - O lugar é um depósito já descoberto e com teto livre: primeiro em casa, depois em colônia, com o maior espaço que sobra.
  - No exterior (pelo capital do Estado), espera o capital entre países.
- **A usina de núcleos não fecha por prejuízo:** é empresa do Estado, o prejuízo é do Tesouro, e o Estado a mantém enquanto a quer. Sem isso, usina e mina fechavam em ciclo, uma sem a outra.
- **Com `war` desligada** não há programa nem empresa do Estado: a série anual de 101 anos fica idêntica à do main.
- **Teste:** `the_programme_opens_a_mine`. Os EUA pedem a mina na própria carnotita e a constroem.

**Conferência de 1940, com o passo 2 e a ogiva consertada** (a ogiva de fissão pedia componentes eletrônicos, que só existem a partir de 1950; por isso o estoque ficava em zero até os anos 1950). Medida sobre o main com o estoque por mercado (#299, desligado) e o aceite geral das usinas do Estado (#300), sem ajuste; EUA, Alemanha e Reino Unido a 0,4% do PIB desde 1940 (`the_pace_from_1940`):

| Fim do ano | 1944 | 1945 | 1946 | 1947 | 1950 | 1955 |
|---|---|---|---|---|---|---|
| EUA, jogo | 9 | 20 | 37 | 60 | 132 | 189 |
| EUA, real | 0 | 2 | 9 | 13 | ~300 | ~2.400 |

- **O que limita os EUA:**
  - em 1943–44, o minério: o preço fica em 270 a 294 (100 sem programa), com uma e depois duas minas;
  - de 1945 em diante, a obra: usina e mina crescem um nível por ano cada (8 e 8 em 1950), e o minério volta a cerca de 80;
  - o estoque sobe de 17 a 24 ogivas por ano até 1950, o que esse ritmo de obra entrega.
- **Dependências anotadas, sem correção agora:**
  1. **A montagem e as mãos de Los Alamos.** O jogo não tem esse passo. Em 1945–47, o real ficou em 2 a 9 ogivas por ano com o físsil de que dispunha, limitado pela montagem e pelos técnicos. No jogo, o núcleo vira ogiva na semana em que chega. Isso explica o excesso de 4 a 5 vezes em 1946–47, junto com o tamanho de um nível de usina, que é uma usina inteira da época.
  2. **A bomba industrial em 1943, dois anos antes da real (1945).** O caminho é o crédito do programa. Com 0,4% do PIB desde 1940, ele empurra a cadeia (fissão, enriquecimento, reator, bomba) a `dollars_per_cost` por ponto. A penalidade de estar à frente da história (`ahead`) freia, mas não basta. Por isso há 9 ogivas já em 1944.
  3. **O orçamento fixo em 0,4% do PIB.** O gasto americano saltou depois de 1950 (Coreia, a corrida da bomba H); os ~2.400 de 1955 vêm daí. O jogo fica em 189. É decisão de quem joga, ou da IA da fase 6, e não regra.

### Passo 3 do físsil: o rádio (U4), atrás da chave `radium`, desligada
Antes da bomba, a mina de urânio trabalha pelo rádio, que os hospitais compram. O urânio sai como
subproduto e, com `market_stock`, fica em estoque.
- **Atrás da chave.** A chave é lida na carga (`GameData::load_with`, `--rule radium`).
  - Desligada, o bem `radium`, o seu lugar nos métodos e a tecnologia `cobalt_teletherapy` saem
    do catálogo e da árvore, que ficam iguais aos do main. O hash de 10 anos e a série de 101
    anos são os do main.
  - O motivo da chave: o rádio muda empregos e PIB do jogo de hoje, e o equilíbrio vem por
    último. Liga junto com a fatia nuclear e o `market_stock`.
- **A mina** (`uranium_mine`): o rádio é o primeiro produto, na razão física com o urânio, de
  3,40e-7 em massa (conta minha pelas meias-vidas), com 80% de recuperação (estimativa).
- **O hospital pede 3,09 mg por nível.** Na produtividade 1, são os ~24 g do mundo por volta de
  1925 (Minerals Yearbook 1930, p. 873; 1934, p. 503) sobre os 3.615 níveis de hospital de 1925,
  que pesam 7.768 vezes a produtividade (conta minha, medido no tick).
  - A primeira versão punha 7 mg, e o jogo pedia 54 g.
- **O rádio some com a teleterapia de cobalto-60.** O campo `fading: [(bem, tecnologia)]` vai no
  método, no dado, e é genérico: o uso do insumo cai com o estágio da tecnologia no país.
  - Metade no industrial e zero no difundido (`econ::week::FADE_*`). **Valores de desenho.**
  - Sem método usando o campo, o tick é o mesmo.
  - A troca de método da economia (10% a mais de lucro) nunca tiraria o rádio do hospital, que
    pesa ~0,03% do custo do nível.
  - A tecnologia `cobalt_teletherapy`, que requer a fissão:
    - demonstrada em 1951: London, Ontário, em 27 out., e Saskatoon, em 8 nov. (LHSC, 2011;
      Houston e Fedoruk, *Encyclopedia of Saskatchewan*; páginas web sem número);
    - industrial em 1953: estimativa, pela primeira unidade na Itália em 1953.
- **A mina segue o minério quando o rádio some.** Uma usina cujo produto principal é um bem que
  some (`Catalogue::fades`) segue o produto que mais vende.
  - Sem isso, a mina de rádio caía a 5% de uso sem comprador, e a falta de minério construía o
    dobro de níveis com pessoal cheio. O Canadá de 2025 ia a +10% do PIB.
  - A regra vale só para esses bens. Aplicada a todo prédio com vários produtos (carne e lã,
    petróleo e gás), mudava o jogo desde 1925.
- **Conferência com a chave ligada** (`tests/radium.rs`), medida e não ajustada:
  - Rádio pedido no mundo, em gramas: 24 em 1925, 31 em 1935, 41 em 1945, 47 em 1955, 38 em
    1965, 10 em 1975 e 0 de 1985 em diante.
    - A teleterapia fica difundida nos EUA em 1965; no Canadá, no Raj e na China em 1975; no
      Brasil em 1985.
    - A queda real do uso não tem série anual com página aqui. O Minerals Yearbook de 1969 diz
      que o rádio "is being replaced gradually", e a AECL parou de refinar rádio em 1950–53.
      Fica como lacuna.
  - Minério de urânio em estoque em 1940: 1.681 t de U3O8 em todos os mercados (913 t no Congo
    belga, 562 t nos EUA). O real é ~1.220 t (conta minha: Congo mais Staten Island; H&A, p.
    26; Jones, p. 79).
  - **101 anos contra a faixa do `17782c2`** (15 rodadas): de 2% a 8% dos territórios fora a 2σ
    por década, o ruído da faixa.
    - Em 1925 são 12%, mas ali o σ da faixa é quase zero.
    - PIB mundial: +0,8σ em 1965, −2,2σ em 1985 e +0,5σ em 2025.
    - Canadá: −0,5σ em 1985, +0,7σ em 2000 e −1,3σ em 2025.
- **Dependência anotada: o preço de um bem sem comprador não cai.** O rádio fica em ~650 por mg
  depois que os hospitais param de comprá-lo. O investimento vê as minas como lucrativas e
  constrói mais: a URSS chega a 195 níveis de mina de urânio em 2025, contra 26 sem rádio.
  - O valor adicionado fica pequeno, porque o rádio não vende.
  - É regra do mercado (economia), a rever quando a chave ligar.

### A montagem da ogiva (item 3 da lista de funções; opção (a) do orquestrador, 2026-11-23)
O passo que faltava entre o núcleo e a arma.
- **Fonte:** Hewlett e Duncan, *Atomic Shield 1947–1952*, AEC, 1969.
  - p. 47: o relatório da AEC a Truman, de 3 abr. 1947, diz que nenhuma das bombas estava
    montada. As equipes civis da guerra tinham se desfeito, e as militares ainda não estavam
    treinadas.
  - p. 134: Los Alamos não tinha linhas de produção nem procedimentos escritos.
- **A regra:**
  - A ogiva pede um núcleo (`weapon_cores`) e um conjunto não nuclear (`weapon_assemblies`): as
    lentes de explosivo, o iniciador, a espoleta e o invólucro.
  - O conjunto é feito pela `weapon_assembly_plant`, empresa do Estado como a usina de núcleos:
    o lucro e o prejuízo vão ao Tesouro, e ela não fecha por prejuízo.
  - O programa pede a usina quando as usinas de núcleos rodam e a bomba pode ser feita. Volta a
    pedir quando o mercado entrega menos de `assembly_shortage` (90%) dos conjuntos que a
    encomenda de ogivas pede.
  - O pedido usa a mesma espera entre pedidos (`plant_weeks`) da usina de núcleos e da mina.
- **Por que um bem, e não a usina entregando a ogiva direto:** a ogiva é uma formação montada
  por encomenda a partir de bens, não produto de prédio. Fazer um prédio entregar formações seria
  uma mudança maior que o bem.
- **Métodos:**
  - `hand_assembly` (bomba atômica, 1945): 2 t de explosivo e a espoleta como equipamento
    elétrico (50) por conjunto. São os insumos que a ogiva pedia antes.
  - `electronic_assembly` (termonuclear, 1950): 1 t de explosivo e 100 de componentes
    eletrônicos.
- **VALOR DE DESENHO, sem fonte:** um nível faz 12 conjuntos por ano nos EUA de 1945. Os
  empregos são os da usina de núcleos, com mais engenheiros.
  - As quantidades de um método valem na produtividade 1: um nível roda as suas quantidades
    vezes a produtividade do prédio onde está.
  - A produtividade americana de 1945 é 7,25, medida no tick. Por isso o dado é 12 ÷ 7,25 =
    1,655 conjunto por ano, com os insumos de um conjunto na mesma proporção.
  - Um nível é um quadro fixo de pessoal: em outro país faz 1,655 vez a produtividade dele.
  - Não há página para a produção de Sandia nem para a do Mark 4 (cerca de 550 feitos de 1949 a
    1951, também sem página). O estoque de 1945–47 é medida, não meta.
  - O preço-base do conjunto (1 milhão, estimativa) deixa o valor adicionado por trabalhador da
    usina na faixa da economia.
- **A unidade, achada pela interface no #334:** a primeira versão deste PR punha 12 no dado.
  Nos EUA de 1945 isso dava uns 87 conjuntos por nível-ano, e a montagem nunca amarrava.
- **Conferência de 1940** (`the_pace_from_1940`; EUA a 0,4% do PIB):

  | Fim do ano | 1944 | 1945 | 1946 | 1947 | 1950 | 1955 |
  |---|---|---|---|---|---|---|
  | EUA, sem a montagem (#313) | 9 | 20 | 37 | 60 | 132 | 189 |
  | EUA, com a montagem | 4 | 8 | 16 | 26 | 60 | 136 |
  | EUA, real | 0 | 2 | 9 | 13 | ~300 | ~2.400 |

  - A usina de montagem tem 1 nível em 1944–45, 2 em 1946–47, 4 em 1950 e 11 em 1955.
  - Há núcleos esperando montagem (0,1 a 0,4) de 1945 a 1950: a montagem amarra.
  - **Leitura minha:** o excesso de 1946–47 cai para 1,8 a 2 vezes (16 e 26, contra 9 e 13). O
    resto é o que travou os EUA naqueles anos: as equipes que se desfizeram com a desmobilização
    (p. 47). O jogo não tem desmobilização de técnicos: fica como lacuna anotada, sem número.
- **A encomenda de ogivas (trocada depois do #336):** antes, o programa encomendava uma ogiva
  por vez (`batch`), entregue com a encomenda inteira. Isso dava exatamente 26 ogivas por ano de
  1950 a 1955, qualquer que fosse o dinheiro ou a obra. Era um teto artificial, não calibração.
  - **A regra agora:**
    - A encomenda cresce, de ogiva em ogiva, até que o que ainda falta comprar valha pelo menos
      o dinheiro do estoque da semana. O dinheiro é 75% da parcela, depois que a bomba pode ser
      feita.
    - O dinheiro do programa e o que as usinas entregam são os únicos tetos.
    - A ogiva entra assim que o seu núcleo e o seu conjunto chegam, uma a uma, como os aviões.
  - **Quando o jogador encerra o programa ou zera a parcela:**
    - a encomenda fica parada com os núcleos e os conjuntos que já tem, visíveis na tela, e nada
      some;
    - o orçamento militar nunca compra a encomenda do programa;
    - um núcleo que já tinha o seu conjunto vira ogiva; o resto espera um programa novo.
    - Teste: `the_order_follows_the_money_and_waits_when_the_programme_ends`.
  - **O que amarra agora** (`war::programme::limit`), nas palavras do jogador:
    - as usinas de núcleos, ou as de montagem, quando o mercado entrega menos de nove décimos do
      que o programa comprou;
    - senão, o dinheiro do programa.
  - **Teto de estoque do jogador** ("parar em N ogivas"): fica para depois, com o save. Hoje o
    jogador freia pela parcela.
  - **Conferência de 1940, medida e não alvo** (`the_pace_from_1940`):

    | Fim do ano | 1944 | 1945 | 1946 | 1947 | 1950 | 1955 |
    |---|---|---|---|---|---|---|
    | EUA, encomenda antiga, 0,4% (#336) | 2 | 6 | 13 | 21 | 49 | 114 |
    | EUA, encomenda nova, 0,4% | 3 | 8 | 24 | 57 | 162 | 352 |
    | EUA, encomenda nova, 1,0% | 0 | 9 | 33 | 66 | 258 | 710 |
    | EUA, real | 0 | 2 | 9 | 13 | ~300 | ~2.400 |

    - A Alemanha fica em 0 / 21 / 61 (1947 / 1950 / 1955) a 0,4% e em 37 / 93 / 197 a 1,0%. O
      Reino Unido fica em 3 / 39 / 109 e em 45 / 133 / 299.
    - **A 0,4%, o dinheiro amarra.** A usina de núcleos para em 4 níveis em 1947, porque o
      núcleo não falta. O estoque sobe cerca de 35 por ano até 1950 e 38 por ano até 1955.
    - **A 1,0%, a montagem amarra até 1950.** São de 44 a 74 núcleos esperando conjunto de 1944 a
      1949. A usina de montagem cresce um pedido a cada 26 semanas, junto com a de núcleos e a
      mina.
    - **Dependências anotadas, sem ajuste:**
      1. O excesso de 1946–47 (24 e 57 contra 9 e 13 a 0,4%) tem duas causas que o jogo não tem:
         - a desmobilização das equipes (Atomic Shield, p. 47);
         - o **programa em ritmo de guerra depois de 1945**: a parcela não cai na paz, e a IA que
           a baixa é da fase 6.
         Com a encomenda nova, o dinheiro compra o que as usinas já podiam fazer: em 1947 os
         níveis de usina são quase os mesmos de antes (núcleos 4 contra 5, montagem 3 contra 2).
      2. O déficit de 1955 (352 ou 710 contra ~2.400) vem da parcela. O gasto americano saltou
         depois de 1950; a parcela fixa de 0,4% é decisão do jogador ou da IA da fase 6.
      3. Um pedido de obra a cada 26 semanas (`plant_weeks`), compartilhado entre núcleos, mina
         e montagem, é valor de desenho e amarra a 1,0%.
- **Com `war` desligada:**
  - o bem e o prédio novos, no fim das listas, mudam o hash de 10 anos para `71d55cda…`;
  - a série anual de 101 anos fica idêntica à do main;
  - o save não muda;
  - nenhuma usina de montagem existe sem programa (`no_core_plant_without_a_programme`).

### O custo da ogiva em minério (PR de dados, substituído pelo passo 1 acima)
A ogiva pedia 60 "kg enriched" de `nuclear_fuel` (30 na termonuclear), cerca de 350 kg de U3O8.
Agora pede 3.600 nas duas gerações, contadas pelo minério que um núcleo real consumiu.
- **Unidade do jogo:** o `nuclear_fuel` é medido em "kg enriched", combustível de reator. A
  difusão gasosa do `buildings.ron` faz 34.100 com 200.000 kg de U3O8, uma razão de 5,87 kg de
  minério por unidade.
- **Núcleo de referência:** o do Little Boy, 64 kg a cerca de 80% de U-235 (Wellerstein, 2025,
  a partir do *Manhattan District History*).
  - Com rejeito de 0,3 a 0,5%, isso pede de 12 a 24 t de urânio natural. **Conta minha** pelo
    balanço de massa do enriquecimento.
  - Em U3O8, são 14,1 a 28,3 t, ou 2.400 a 4.800 "kg enriched" (**derivado**).
  - O meio da faixa, **3.600**, é o valor do dado (**derivado**), igual a 21,1 t de U3O8 por ogiva.
- **Termonuclear:** fica igual à fissão até haver fonte para o físsil de um primário
  (**estimativa**, não medida).
- **Rota do plutônio:** falta. Não há reator de produção nem reprocessamento. Toda ogiva do jogo
  sai do enriquecimento.
  - **O plutônio poupa minério**, de duas a três vezes. O texto anterior dizia o contrário, a
    partir de uma estimativa minha sem fonte (0,2 a 0,25 kg de Pu por t), e estava errado.
  - O núcleo do Fat Man era de 6,15 kg de liga de Pu-Ga (Sublette, *Nuclear Weapons FAQ*, §8.1.1.1,
    a partir de LA-3067, p. 45).
  - Um reator de baixa queima dá cerca de 0,9 kg de Pu por t de urânio natural: 9,2 kg de 10,2 t
    de combustível no exemplo do CIRUS (IPFM, *Global Fissile Material Report 2006*, p. 27).
  - Isso dá cerca de 6,8 t de urânio natural por núcleo (**conta minha**), contra 12 a 24 t do
    Little Boy.
  - É a rota de quem não tem difusão, e também a mais barata em minério.
- **Teste:** `tests/warhead_cost.rs` lê a razão da usina e confere que cada geração custa de 14,0 a
  28,5 t de U3O8. Hoje dá 21,1 t.

**Conferência de 1940 com o custo novo** (medida, não meta; sobre o #257, com EUA, Alemanha e
Reino Unido a 0,4% do PIB desde 1940-01-01; o dinheiro está em dólares de 2011):
- **Estoque americano no fim do ano:**

  | | 1945 | 1946 | 1947 | 1954 | 1955 | 1960 |
  |---|---|---|---|---|---|---|
  | Jogo | 0 | 0 | 0 | 100 | 110 | 520 |
  | Real | 2 | 9 | 13 | — | ~2.400 | ~18.600 |

  - O real vem de Norris e Kristensen (2010) e, para 1945–47, do DOE (1993).
  - Reino Unido e Alemanha têm o primeiro lote de 10 em 1946 e 1947.
- **Pesquisa:** a bomba fica industrial nos EUA em 1943; a real ficou pronta em 1945.
- **Usinas:** os EUA chegam a 24 níveis em 1945 e a 34 em 1950. Sem minério, todos fecham no ano
  seguinte e são reconstruídos.
- **Minério:** a extração mundial do jogo é de 311 t de U3O8 em 1945. Os 24 níveis pediriam
  cerca de 250.000 t por ano.
- **Custo da primeira ogiva** (os EUA, até o primeiro lote em 1954):
  - Um nível custa cerca de 68 milhões de dólares de 2011, ou uns 5,4 milhões de 1945 pelo CPI-U
    (fator de cerca de 12,5, **conta minha**).
  - Os níveis vistos de um fim de ano ao outro somam pelo menos 84 construídos. São cerca de 5,7
    bilhões de 2011, ou uns 460 milhões de 1945 (**conta minha** a partir da medida).
  - A operação de um lote de 10 compra 36.000 "kg enriched", a 2.000–2.600 por unidade: 72 a 94
    milhões de 2011.
  - Na fonte, Y-12, K-25 e S-50 custaram cerca de 770 milhões de dólares de 1945 em construção
    até dezembro de 1945 (Hewlett e Anderson, *The New World*, 1962, p. 723).
  - O programa inteiro gastou 29 bilhões de 2011 até 1945 e 52 bilhões até 1954. O Projeto
    Manhattan custou cerca de 2 bilhões de 1945, uns 25 bilhões de 2011.
- **Diferenças anotadas, sem ajuste:**
  - **Tamanho do nível civil:** em minério, um nível vale cerca de três Oak Ridges. Uma usina
    sozinha bastaria se houvesse minério.
  - **Sem estoque de minério rico:** o Projeto tinha cerca de 6.000 t de óxido no fim de 1944
    (pp. 291–292). No jogo, as minas de 1925 extraem dezenas de toneladas.
  - **As minas não respondem à demanda:** o preço do minério sobe, mas nenhuma mina abre por isso.
  - **Sem a rota do plutônio:** depois de agosto de 1945, a produção real seguiu também pelo
    plutônio, a rota alternativa ao enriquecimento.

**Ordem de grandeza na década de 1960:**
- O jogo extrai cerca de 3.500 t de U3O8 por ano no mundo em 1960, o bastante para cerca de 165
  ogivas por ano a 21,1 t cada (medido).
- O mundo livre extraía cerca de 35.000 a 40.000 t por ano entre 1959 e 1961. A fonte é a tabela
  do *Minerals Yearbook* do US Bureau of Mines, em toneladas curtas, com o ano de cada coluna
  ainda por conferir. Isso daria umas 1.700 a 1.900 ogivas por ano.
- O estoque americano subiu cerca de 3.000 por ano entre 1955 e 1960. Dezenas de milhares de
  ogivas **não cabem** no minério nem do mundo real com núcleos só de urânio a 21 t cada.
- A diferença é o **núcleo menor das gerações seguintes** (reforço, núcleo composto).
  - O arsenal real usou da ordem de 7 a 10 t de U3O8 por ogiva, contra 21 do Little Boy
    (**estimativa sem fonte conferida**).
  - O plutônio também conta: poupa de duas a três vezes o minério por núcleo (ver acima, com a
    fonte).
  - Fica anotada para a fatia do físsil: o físsil por geração (U3), a rota do plutônio (U2) e as
    minas que o programa encomenda (U1).

### Passo 3, feito: o degrau nuclear na crise (N3, N4, N9)
Atrás de `war`, com estado em `NuclearState` (save 38).

- **N3, o teste:** `GameCommand::NuclearTest` (aba Forças, "Testar a arma") marca o país como
  testado na semana seguinte, se ele tiver ao menos uma ogiva. Daí em diante, o arsenal conta
  inteiro para todos; antes, os outros contam a metade (`opaque_weight`). O teste não se desfaz.
- **N4, a coerção:** quando quem exige tem segundo golpe garantido e o alvo não, segundo a leitura
  do alvo (a de um arsenal não testado conta a metade), a razão de força para ceder um pedido
  periférico cai para `nuclear_coercion` (500‰, em `crisis.ron`). O existencial nunca cede.
  - A tela da crise diz quando há coerção.
  - Com a N10 (abaixo), a metade fixa deu lugar ao termo nuclear somado à razão. O teste é
    `coercion_weighs_on_the_periphery_only`.
- **O teto bloqueia a declaração:** toda semana, o sistema de forças marca as crises em que o
  teto de quem exige contra o alvo, segundo a própria leitura, fica abaixo de `War`
  (`NuclearState::blocked`).
  - A declaração dessas crises não sai; a crise fica, e só resta recuar.
  - A tela mostra o motivo e desativa o botão de declarar.
  - A IA, que hoje não exige, recua como antes.
- **N9 na crise:** o guarda-chuva entra pelo balanço. A França, obrigada a defender a
  Tchecoslováquia e com segundo golpe garantido, bloqueia a declaração da Hungria
  (`the_umbrella_blocks_the_declaration`).
- **Fica para o passo 4:** o risco semanal de escalada entre dois lados com segundo golpe garantido
  pesando na decisão da IA de declarar, e o custo de reputação do teste com os não nucleares.

### O guarda-chuva e a direção da guerra (NU1), atrás da chave `umbrella_direction`, desligada
Decisão do dono em 2026-12-03 (NU1, recomendada), sobre a pergunta que veio da tela do #525.

- **O problema:**
  - O N9 somava ao lado de um país os protetores que a defesa chamaria se o outro o atacasse.
  - Também na crise em que ele exige, isto é, na guerra que ele próprio declararia.
  - "Quem entraria" (`war::third::who_would_join`) lê a direção certa: na guerra que o país
    declara, uma cláusula de defesa não chama ninguém.
- **A regra:**
  - Na guerra que o país declara, ou na crise em que exige, contam só os aliados que entrariam no
    ataque dele: cláusula `Offence`, contra o alvo, nem suspensa nem barrada.
  - A bomba de quem só o defende não conta.
  - O guarda-chuva vale para o lado atacado.
- **Onde:** `war::balance::balance_by`, com `attacker`. `balance(a, b, …)` lê `a` como quem
  ataca, e todo chamador do sim já passa quem exige ou declara primeiro (IA13, FN11, N-IA, o teto
  e a coerção). A tela da crise passa quem exige; a da guerra, o lado que declarou.
- **O caso do #525** (`tests/war_umbrella_direction.rs`): a Polônia exige um estado da URSS. Os
  EUA a defendem por acordo, com 600 ogivas testadas; a URSS tem 40.

  | | sem a chave | com a chave |
  |---|---|---|
  | a Polônia exige: ogivas do lado dela | 600 (EUA, França, Romênia) | 0 (ninguém entra no ataque) |
  | teto da Polônia | uso da arma | guerra convencional |
  | chance de escalada em 52 semanas | 229 por mil | 0 |
  | a URSS ataca: ogivas do lado da Polônia | 600 | 600 (o guarda-chuva vale) |

  Com uma cláusula `Offence` dos EUA, as 600 voltam a contar no ataque
  (`an_ally_that_joins_the_attack_counts`).
- **Na tela** (print 436; `tests/nuclear_reach_layout.rs`,
  `the_demand_reads_without_the_umbrella`):
  - quem ataca vê "Entram ao lado deste país na guerra que ele declarar contra …", ou "Nenhum
    aliado entra…" quando ninguém entra;
  - quem é atacado segue vendo "Sob o guarda-chuva…".
- **Hash:** desligada, o de 10 anos é igual ao do main.

### Passo 4: o uso e a consequência (N5, N6, N7)
Está em `war::nuclear_use`, atrás de `war`, no save 39. Os parâmetros ficam em `rules.ron`
(`nuclear`) e são estimativas de desenho, a conferir contra as fontes.
- **O comando `NuclearUse`:** dá o alvo (um país em guerra com quem usa), o modo e o número de
  ogivas.
  - Sai na semana seguinte, com o que os lançadores carregam (as ogivas sem lançador ficam no
    depósito).
  - A defesa antimíssil do alvo para a sua parcela. Cada ogiva que chega é um efeito.
  - O uso conta como teste (N3).
- **Contravalor:**
  - mata nas cidades do alvo, pela densidade do alvo (abaixo, "Densidade do alvo"), e não mais um
    número fixo por ogiva;
  - derruba níveis de edifício no dobro da parcela da população morta (`wreck_factor`).
  - Fonte de escala (RERF, FAQ, Q1, mortos agudos nos dois a quatro primeiros meses):
    Hiroshima, 90 a 166 mil de 340 a 350 mil; Nagasaki, 60 a 80 mil de 250 a 270 mil. O texto
    anterior dava 70 a 140 mil e 40 a 70 mil, números que a RERF não confirma.
- **Contraforça:** mata um décimo disso (`counterforce_civilians`) e põe 20 mil homens das forças
  de terra do alvo fora da guerra por ogiva (`counterforce_men`), em proporção em cada formação.
- **Apoio (N6):**
  - Os mortos de cada país atingido ficam em `NuclearState::dead` e entram no termo de baixas do
    seu apoio à guerra, somados aos da frente.
  - O apoio de quem usa não lê nada do uso.
  - Medido no teste: 8 ogivas de contravalor sobre a Polônia levam o apoio dela de 779 a 742 em
    cinco semanas, e o da Alemanha fica igual (288).
- **Reputação:** quem usa leva uma mancha na reputação de segurança de dois anos do custo das suas
  forças (`use_stain`). Para comparar: uma chamada de defesa não atendida vale um ano.
  - Fica de fora o chamado aos aliados do atingido. Os aliados com cláusula de defesa já entraram
    na declaração (W4), e o uso não chama de novo.
- **Retaliação proporcional (N5):**
  - A IA atingida, com ogivas prontas, responde na semana seguinte no mesmo degrau e com o mesmo
    número.
  - Sem forças de terra, responde com tudo, em contravalor.
  - A resposta não é respondida de novo.
  - O risco semanal de subir entre dois lados seguros fica para a IA da fase 6.
- **O tabu (N7):**
  - É um estoque mundial de 0 a 1.000.
  - Cresce um vigésimo (`taboo_years` 20) a cada janeiro em que há ogiva no mundo e o ano anterior
    não teve uso.
  - Cada uso o corta à metade (`taboo_cut`).
  - A IA atacada usa primeiro só com a população metropolitana sob o inimigo acima de uma linha.
    A linha vai de 30% sem tabu (`first_use_occupied`) a 100% com o tabu inteiro (Tannenwald,
    *The Nuclear Taboo*, 2007).
- **A tela:** a janela "Guerra", sob o painel de dissuasão, mostra:
  - o modo e as ogivas;
  - os mortos estimados e os homens postos fora da guerra;
  - a mancha, a resposta esperada e o tabu, com os anos desde o último uso.
  "Lançar…" pede a confirmação, que diz a frase do que muda, com ponto de restauração antes.
- **Testes** (`tests/war_nuclear_use.rs`, Alemanha jogada contra a Polônia):
  - contravalor com mortos, edifícios e mancha;
  - contraforça com menos civis e homens fora;
  - sem lançador, nada sai;
  - a resposta no mesmo degrau;
  - os mortos pesam só no atingido;
  - o tabu cresce e cai;
  - a IA só usa primeiro depois da linha.
- **A precipitação (N8)** está no passo 4b, logo abaixo.

### Densidade do alvo (item 5 da lista de funções; opção (b) do orquestrador, 2026-11-19)
Está em `war::target`, atrás de `war`. Os três leitores usam a mesma função: o golpe (`strike`), o
dano inaceitável da dissuasão (`balance`: quantas ogivas até um quarto da população) e a tela
(`nuclear_view`). O `killed_per_warhead` saiu.
- **A regra:**
  - A população urbana de cada região metropolitana é uma cidade cuja densidade cai do centro,
    `D(r) = D0·e^(−r/r0)`, com `r0 = √(U ÷ 2πD0)`.
  - As áreas letais das ogivas que caem nela se somam num disco de raio `R`, e morrem os de
    dentro: `U·[1 − (1 + x)·e^(−x)]`, com `x = R/r0 = √(2·A·D0/U)`.
  - Cada ogiva vai para a cidade onde mata mais. A primeira mata na densidade do núcleo; as
    seguintes chegam aos subúrbios. O retorno cai pela forma, sem número-alvo.
  - Nunca passa da população urbana da região: há teste com 500 ogivas numa cidade só.
  - A conta é toda inteira (partes por bilhão), igual em qualquer máquina.
- **`core_density` = 9.900 por km².** É a densidade a menos de 0,6 milha do marco zero em
  Hiroshima (25.800/mi²) e Nagasaki (25.500/mi²), da tabela 12.09 de Glasstone e Dolan, *The
  Effects of Nuclear Weapons*, 1977, p. 544. São cidades japonesas de 1945, de madeira e sem
  aviso: o valor serve de teto para outras épocas. A variação por país é lacuna.
- **`lethal_km2_per_emt` = 132.** Conta minha, sobre a mesma tabela: os mortos de cada anel
  divididos pela densidade do anel.
  - Hiroshima dá 8,46 km² para 12,5 kt; Nagasaki, 9,03 km² para 22 kt (p. 36).
  - Juntas, são 17,5 km² para 0,132 EMT.
  - Separadas, dão 157 e 115 km² por EMT. Nagasaki teve morros que abrigaram parte da cidade.
- **A população rural fica fora do alvo** por construção. A precipitação (N8) é que a alcança.
  Se as cidades de um país não somam um quarto da população, o dano inaceitável fica fora de
  alcance (`balance::UNREACHABLE`).
- **Ponto em aberto, levado ao dono (2026-11-23): o critério de McNamara tinha duas pernas.**
  Era 20 a 25% da população e cerca de metade da capacidade industrial (Enthoven e Smith, 1971).
  - O jogo só lê a primeira perna, e a população rural fica fora do alvo.
  - Por isso, contra um país pouco urbano, "um quarto do povo" fica difícil ou inalcançável. Foi
    o que virou a decisão das 3.000 ogivas de fissão no #322.
  - A segunda perna, a indústria, entraria pelo `wreck_factor` sobre os níveis de edifício das
    cidades atingidas.
  - A regra não muda agora.
- **Conferência, medida e não alvo** (`tests/war_target.rs`; os dois mundos vêm de uma rodada
  desde 1925 com a guerra desligada, a série do main):
  - **Japão de 1945:** 65,1 M de pessoas, 52,6 M nas cidades (81%), 19 cidades. A maior é
    JPN-TOKYO, com 4,33 M.
    - Uma ogiva de 12,5 kt mata 62.620 na maior cidade. Hiroshima real: 68.000 mortos de 256.300
      em risco.
    - Uma de 22 kt mata 89.367 (Nagasaki real: 38.000 de 173.800).
    - É leitura, não conferência: a densidade do núcleo saiu da mesma tabela, e o jogo atira na
      maior cidade, não em Hiroshima.
  - **União Soviética de 1964:** 340,5 M de pessoas, 217,3 M nas cidades (64%), 110 cidades. Os
    36% rurais ficam intocados.

    | EMT | ogivas | mortos | parcela da população | real (FRUS) |
    |---|---|---|---|---|
    | 100 (de 1 EMT) | 100 | 61,8 M | 18,2% | 15% |
    | 200 (de 1 EMT) | 200 | 99,0 M | 29,1% | 21% |
    | 100 (de 0,076) | 1.315 | 65,1 M | 19,1% | — |
    | 400 (de 1 EMT) | 400 | 139,6 M | 41,0% | — |

    O real vem de Enthoven e Smith, 1971, *How Much Is Enough?*, p. 207, como o FRUS 1964–68,
    vol. X, doc. 102, cita.
    - O jogo passa o FRUS em 1,2× com 100 EMT e em 1,4× com 200. O retorno cai, mas menos que no
      real.
    - **Leitura minha:** o núcleo japonês de 1945 é mais denso e mais frágil que a cidade
      soviética de 1964. Além disso, a URSS do jogo tem 340 M de pessoas e 64% urbanas, contra
      cerca de 228 M e cerca de metade urbana na real. Esses dois números estão sem página aqui:
      é dependência da demografia, anotada e não corrigida.
    - Para um quarto da população soviética de 1964 são precisas 155 ogivas de 1 EMT, 127 de
      1,25 e 2.003 de 0,076.
- **O que muda nos testes N1–N10** (todos com o mundo de 1925):
  - **Uma decisão vira:** "3.000 ogivas de fissão em 1.500 bombardeiros" deixa de dissuadir a
    URSS. Matam 32,3 M, abaixo do quarto (35,2 M); antes eram 37,4 M.
  - Nenhuma outra decisão muda: os EUA de 1962 seguem com segundo golpe, Cuba cede, Berlim não
    cede e a Coreia não muda.
  - O dano inaceitável muda em número de ogivas:
    - o da URSS, em ogivas americanas: de 77 para 117;
    - o dos EUA, em ogivas soviéticas: de 70 para 49;
    - o da China em 1950, em ogivas americanas: de 4.245 para 8.645.
  - Os EUA de 1962 matam 47,3 M, e não mais 141 M: as cidades da URSS de 1925 saturam.
  - Os termos da N10 caem de ±20.641 para ±13.584.

### Passo 4b: a precipitação (N8)
O dono pediu uma perda de produtividade gradual, que cai com os anos e fica à vista como estoque.
Está em `war::nuclear_use::fallout`, atrás de `war`, no save 40 (feita; o texto antigo a chamava de
rascunho).
- **A perda:** cada ogiva que chega tira `fallout_loss` (10%) da produtividade da região onde cai.
  - As regiões dos estados vizinhos perdem `fallout_downwind` disso (três décimos, 3%). Sem
    vento no mapa, todos os vizinhos fazem as vezes do lado de sotavento.
  - A perda se compõe sobre o que resta, até `fallout_cap` (90%).
  - Os três números são **estimativa**, a conferir. Escala de referência: depois de Chernobyl,
    cerca de 784 mil hectares de terra agrícola saíram de uso (IAEA, *Chernobyl's Legacy*,
    2005).
- **O estoque:** `NuclearState::fallout` guarda, por região, a parcela perdida. A produtividade da
  região (`tfp`) fica em `1 − parcela` do que seria sem ela.
- **O tempo:** a cada janeiro, a parcela cai a `fallout_keep` (977‰), a meia-vida de 30 anos do
  césio-137, e a produtividade volta junto. Abaixo de 1‰, some.
  - O crescimento anual da produtividade (`econ::yearly`) segue por cima. Por isso o
    alcance do líder pode fechar parte da perda mais cedo (**leitura minha**, a medir numa
    rodada longa).
- **A tela:** a janela "Guerra" lista, estado por estado, quanto da produtividade cada lado perdeu,
  com a meia-vida.
- **Fica de fora:** o vento. Os mortos tardios por câncer são a N11, logo abaixo.
- **A perda chega à produção:** a `tfp` da região é a que todas as usinas leem (`econ::plant_tfp`).
  A região produz menos com os mesmos trabalhadores. A população que sobra continua consumindo, e
  o mercado fecha pelo preço. Nada é criado nem destruído pela regra; só a produtividade muda.
- **Conferência de sanidade, sem ajuste:**
  - Hiroshima e Nagasaki se reconstruíram em cerca de uma década. As duas foram explosões no ar,
    com pouca precipitação local.
  - A premissa do césio-137 segura a perda por 30 anos.
  - A regra de hoje não distingue explosão no ar de explosão no solo, e isso pesa para
    superestimar a perda num ataque a cidade.
  - **O tipo de explosão (atrás de `fallout_by_burst`, desligada; a recomendada do orquestrador em
    2026-12-01, sem comando novo; a escolha no `NuclearUse` é a N12, com o dono):** o alvo decide.
    O contravalor explode no ar sobre as cidades; o contraforça, no solo sobre as forças.
    - `fallout_loss` vale para a explosão no solo: Glasstone e Dolan, *The Effects of Nuclear
      Weapons*, 3ª ed. (1977), §9.59, p. 414: "it will be assumed here that 60 percent of the total
      radioactivity from a land surface burst weapon will be in the early fallout".
    - A explosão no ar não deixa precipitação local: "the deposition of early fallout from an air
      burst will generally not be significant" (§9.48, p. 409); "very little early (or local)
      fallout" (§9.122, p. 442). `fallout_air: Some(0)` em `data/military/rules.ron`.
    - Com a chave, o ataque contravalor tira a produtividade só pela destruição (passo 4), sem o
      estoque de precipitação; o contraforça deixa os 10 % e os 3 % dos vizinhos de antes.
    - **Teste:** `the_burst_decides_the_local_fallout`: contravalor 0, contraforça 100 por mil;
      desligada, os dois 100.
    - A altura até a qual há precipitação local (H = 180 W^0,4 pés, §2.128, p. 71) fica de fora:
      o jogo não tem a altura da explosão.
- **Teste** (`the_fallout_takes_productivity_and_decays`, Alemanha contra a Polônia):
  - uma ogiva leva a região atingida a 0,900 da produtividade do mundo sem o ataque;
  - os vizinhos perdem 30‰, inclusive um estado alemão;
  - um ano depois, o estoque é de 97‰ e a produtividade volta a 0,906.

### Mortes tardias pela precipitação (N11, atrás de `fallout_deaths`, desligada)
O dono decidiu na recomendada (2026-12-02); o orquestrador pediu o estoque intermediário (gradual
como na vida real). Código em `war::late`, chamado no passo anual do N8 (`fallout_year`), antes do
decaimento. Estado em `WarState::late`, no save 62 (60 é o da EG1, 61 o da NB1). Sem comando
novo.
- **Por que um estoque:** o câncer por radiação tem latência. A leucemia aparece em poucos anos, o
  tumor sólido em uma década ou mais. Morrer no mesmo ano da dose ignora isso. Então a dose do ano
  entra num estoque de **mortes comprometidas** por região, e o estoque sai aos poucos.
- **A dose:** a cada janeiro, a gente da região recebe `dose` microsieverts por ‰ de precipitação
  (`NuclearState::fallout`). **Valor de desenho:** 100 µSv por ‰, ou seja, 10 mSv por ano numa
  região com 100‰ (uma explosão no solo). O N8 guarda perda de produtividade, não dose; a ponte
  entre os dois é esse número, a calibrar com Semipalatinsk.
- **O risco:** cada sievert compromete `risk` mortes por mil pessoas: 57. Fonte: BEIR VII (National
  Research Council, 2006), *report in brief*, Tabela 1, p. 3: mortes a mais por 100 mil pessoas
  expostas a 100 mSv, câncer sólido e leucemia, 410 + 70 nos homens e 610 + 50 nas mulheres. A
  média dos dois, 570 por 100 mil a 0,1 Sv, dá 57 por mil por Sv (**conta minha**). O modelo é
  linear sem limiar, como o relatório sustenta.
- **A saída:** o estoque morre a `release` = 100‰ por ano (**valor de desenho**: média de dez anos,
  entre os poucos anos da leucemia e a década ou mais do tumor sólido). Sem fonte com página para
  a latência, fica marcado.
- **A ordem em janeiro:** primeiro morre a parte do ano do estoque, depois a dose do ano soma ao
  estoque, depois a precipitação decai (`fallout_keep`). Quem morre sai da população da região e
  da pirâmide de idades (`occupation::kill_civilians`).
- **A conta dos mortos:** os mortos tardios ficam por país em `WarState::late.dead`, à parte dos
  mortos do ataque (`NuclearState::dead`). Por isso **não** pesam no apoio à guerra: chegam anos
  depois, quase sempre na paz.
- **Teste** (`war_nuclear_use::the_fallout_commits_late_deaths_that_come_over_years`, Alemanha
  contra a Polônia, uma ogiva contraforça):
  - em janeiro de 1926, a região atingida (3.619.339 pessoas, 100‰) tem 2.059 mortes comprometidas
    e nenhum morto ainda (a conta: 3,62 milhões × 100 × 100 × 57 / 10⁹ ≈ 2.063);
  - em janeiro de 1927, já morreram 344 poloneses (a região e os vizinhos), e o estoque da região
    sobe a 3.889, porque a dose do ano soma mais do que sai;
  - os mortos do ataque não mudam; desligada, nada é comprometido.
- **Medida** (`war_nuclear_use::late_deaths_measure`, ignorada; saída em
  `target/n11/measure.txt` do ramo): a mesma ogiva contraforça, com 77.576 mortos do ataque. A
  região atingida (603) fica com 100‰ e seis regiões vizinhas com 30‰.

  | janeiro | precipitação na região (‰) | comprometidas na região | comprometidas em todas | mortos tardios (todos) |
  |---|---|---|---|---|
  | 1926 | 97 | 2.059 | 3.847 | 0 |
  | 1927 | 94 | 3.889 | 7.258 | 381 |
  | 1930 | 85 | 8.195 | 15.211 | 3.414 |
  | 1935 | 75 | 12.561 | 22.893 | 12.762 |
  | 1940 | 65 | 14.772 | 26.066 | 24.970 |
  | 1945 | 55 | 15.566 | 26.265 | 38.126 |

  - O estoque sobe por uns quinze anos e para de crescer perto de 1943 (26.477), quando a dose
    do ano, que cai com a precipitação, se iguala ao décimo que sai.
  - Em vinte anos, os mortos tardios chegam a 38.126, cerca de metade dos mortos do ataque, e
    seguem chegando; 34.928 deles na Polônia, o resto nos vizinhos de outros países.
  - **Leitura minha, sem fonte para comparar:** a ordem de grandeza depende quase toda da dose
    por ‰ (valor de desenho). É o número a calibrar com Semipalatinsk.
- **Neutra:** desligada, 10 anos dão o hash do main; ligada, 101 anos também, porque sem ataque
  nuclear não há precipitação.
- **Fontes que faltam:** Glasstone e Dolan e Simon e Bouville (2002, Semipalatinsk) para a dose
  por precipitação e para a latência; sem página, os dois valores seguem marcados como desenho.
- **Tela** (interface 2, janela "Guerra", na lista da precipitação por estado): ao lado da perda de
  produtividade, "mortes comprometidas" (o estoque) e "mortos tardios até agora", com a frase "o
  câncer da radiação aparece anos depois; o estoque cai à medida que as mortes chegam".

### Decisões do jogador, cada uma com tela e `player_commands`
- `NuclearProgram` (Agendas → Forças): parcela, anos estimados, custo.
- `NuclearTest` (Agendas, com confirmação): torna a posse pública (N3); custa reputação com os não
  nucleares.
- `NuclearDoctrine` (aba Forças): sem primeiro uso ou primeiro uso, mais o nível de alerta.
- `NuclearUse`: decisão rara, na janela "Guerra".
  - O jogador escolhe o alvo (contraforça numa frente, ou contravalor em estados) e o número de
    ogivas.
  - Antes de confirmar, a tela mostra os mortos estimados, a reputação, a retaliação esperada e o
    tabu.
  - Confirmação dupla e ponto de restauração automático.

### Conferências (passo 5), medidas
`tests/war_nuclear_conferences.rs` põe as forças de cada época no mapa de 1925, com a população de
1925, e lê o que as regras dão. É medida, não meta.

**Fontes das forças:**
- Norris, "The Cuban Missile Crisis: A Nuclear Order of Battle", Wilson Center, 24/10/2012 (versão
  aberta do Nuclear Notebook, *Bulletin* 68(6), 2012):
  - EUA: cerca de 3.500 ogivas prontas (p. 15); 182 ICBMs (p. 15); 7 submarinos Polaris com 112
    mísseis em patrulha (p. 17); 1.479 bombardeiros prontos em 4/11 (p. 22).
  - URSS: cerca de 300 ogivas prontas (p. 15); 42 ICBMs (p. 25, segundo Karlov); cerca de 160
    bombardeiros pesados (p. 27). Os submarinos de mísseis não tiveram papel (p. 25).
- 1950: 369 ogivas americanas e 5 soviéticas (Norris e Kristensen, 2010, a tabela anual). Sem
  mísseis.
  - Os bombardeiros capazes não têm fonte conferida. O caso dá um bombardeiro por duas ogivas
    (**estimativa**).
- Coreia: Truman disse em 30/11/1950 que o uso esteve "em consideração ativa", e a Casa Branca
  disse no mesmo dia que nenhuma autorização foi dada (FRUS 1950, vol. VII, doc. 909, p. 1262).

**Cuba, outubro de 1962 (medido):**
- **Segundo golpe dos EUA garantido:** 1.589 ogivas entregues depois de um primeiro golpe
  soviético, contra 191 que a URSS tem por inaceitáveis.
  - A URSS não tem segundo golpe: entrega 0 contra 174.
  - Teto: EUA no uso nuclear, URSS na crise. A dissuasão não é mútua.
- **A exigência periférica dos EUA à URSS** ("retirar os mísseis", posta como um pagamento
  pequeno): há coerção, e a razão pedida cai à metade, para 1,5×. Ainda assim a URSS **não
  cede**, porque a força de terra americana é 0,25 da soviética.
- **Os EUA podem declarar guerra:** nada os bloqueia.
- **Diferenças com a história, sem ajuste:**
  1. **O ceder lê a força de terra.** A coerção nuclear só divide a razão. Na crise real, a
     assimetria nuclear (17:1, Gribkov, p. 8) pesou sozinha. **Leitura minha:** a coerção
     precisaria somar a assimetria nuclear à razão de forças, e não só reduzir o limiar.
     **Feito pela N10 (#271):** o termo nuclear entra somado à razão, e a URSS cede em Cuba (ver
     "Regras decididas depois das medidas").
  2. **Os EUA não são contidos.** Falta a "Europa como refém": a URSS ameaçando os aliados
     europeus dos EUA com força de terra e mísseis de alcance médio, ou seja, o guarda-chuva ao
     contrário. Falta também o peso do risco de escalada na decisão, que é da IA da fase 6.
  3. **Com um oitavo dos bombardeiros em alerta**, como na crise, nada muda: o segundo golpe vem
     dos submarinos e dos bombardeiros que sobrevivem.
  4. **A população é a de 1925** (URSS ~147 milhões), não a de 1962.

**Coreia, 1950–53 (medido):**
- Com 369 ogivas, os EUA têm segundo golpe garantido contra a URSS, que tem 5 ogivas e nenhum.
  Contra a China, o teto é coerção nuclear.
- **Em guerra com a China, a IA americana não usa primeiro** com tabu 0, 200 ou 1.000.
- **Leitura minha:**
  - O resultado bate com a história, mas pelo motivo errado. A regra de primeiro uso (N7) só olha
    a ocupação da metrópole, e os EUA não são ocupados.
  - A ponderação de três custos que explica o não uso (a reputação com os aliados, o tabu e a
    reserva contra a URSS; Dingman, Tannenwald) não existe na IA. Fica para a IA da fase 6.
  - Um jogador americano pode usar a arma. A tela mostra a mancha, a resposta esperada e o tabu.

### Regras decididas depois das medidas: G9 e N10
- **G9 (o dono, 2026-11-19: opção (b)):** com `occupation_by_advance`, a população de um estado
  conta como sob o inimigo na proporção do avanço inimigo sobre a profundidade do estado
  (`war::support::under_enemy`). O estado só troca de dono no fim do avanço.
  - O limiar continua: 500‰ com a capital tomada, 900‰ sem ela.
  - A tela de ocupação (#266) lê a mesma conta.
  - Medida (`tests/war_g9.rs`, Alemanha jogada contra a Polônia, sem tratados): a população sob o
    inimigo aparece desde a primeira semana. O governo cai na semana 9, contra a 12 de antes. A
    Hungria contra a Tchecoslováquia cai em uma a duas semanas nas duas regras.
  - A Argélia (G6) não muda: 5,9 anos, porque a metrópole não é ocupada.
  - Alemanha 1914–18 e Vietnã não leem a ocupação.
- **N10 (o dono, 2026-11-19: opção (a), simétrica):** na exigência periférica, `weigh_crisis` soma
  à razão de força de terra a vantagem nuclear de um lado só de quem exige. Essa vantagem é o que
  o seu segundo golpe entrega sobre o dano inaceitável do alvo, na leitura do alvo. A vantagem do
  alvo, contada do mesmo jeito, é descontada (`Weighing::nuclear`).
  - O existencial continua sem ceder.
  - A tela da crise mostra o termo e quem coage ou dissuade.
  - Testes (`n10_coercion_and_theatre`):
    - Cuba 1962: a URSS cede, com termo de +8,3×.
    - Berlim 1961: os EUA não cedem, com termo de −8,3×, e a URSS não pode declarar.
    - Coreia 1950: a China não cede.
  - **Ressalva das entradas:**
    - os exércitos e as marinhas são os de 1925 do jogo;
    - Berlim usa os arsenais de 1962 (estimativa, porque 1961 não tem fonte aqui);
    - os bombardeiros de 1950 são estimativa.
  - **Fica para uma fatia futura:** a variante (b), a razão no teatro, pelo que cada lado leva até
    lá com o controle do mar e do ar da zona. Ela pede o controle de zona lido em tempo de crise.

### Decisões do dono (2026-11-19, todas na recomendação levada pelo orquestrador)
- **N1:** o programa é decisão explícita, com orçamento e anos (feito no passo 2).
- **N2:** imitação mais lenta das armas e partilha por cláusula entre aliados (a imitação está no
  passo 2; a cláusula espera os tratados).
- **N3:** a posse só é conhecida depois do teste; sem teste, o arsenal conta a metade (no dado
  desde o passo 1).
- **N4:** contra quem coage de um lado só, o alvo cede mais fácil no periférico; no existencial,
  nunca.
- **N5, retaliação proporcional:** a resposta fica no mesmo degrau (contraforça por contraforça,
  cidade por cidade), com o risco semanal de subir. O contravalor total fica para quem recebeu
  contravalor ou perdeu a capacidade de responder de outro jeito.
- **N6:** nada direto no apoio interno de quem usa.
- **N7, tabu como estoque:** o limiar sobe devagar com os anos sem uso no mundo e cai a cada uso,
  para todos (Tannenwald, *The Nuclear Taboo*, 2007). A tela mostra os anos desde o último uso.
- **N8, precipitação: fora desta fatia, mas decidida como fatia seguinte ao uso.** Nos estados
  atingidos e nos que ficam a sotavento, a terra e a saúde perdem produtividade por anos.
  - Fonte: depois de Chernobyl, cerca de 784 mil hectares de terra agrícola saíram de uso na
    Bielorrússia, na Rússia e na Ucrânia (IAEA, *Chernobyl's Legacy*, The Chernobyl Forum,
    2005).
  - Fonte: a precipitação dos testes de Semipalatinsk sobre as regiões vizinhas (Simon e Bouville,
    *Health Physics* 82(5), 2002).
  - Vem depois do passo 4.
- **N9:** o guarda-chuva é dado pelo aliado com cláusula de defesa (no dado desde o passo 1).

### Para a IA da fase 6
- proliferação: quem começa o programa e quem fica sob guarda-chuva;
- corrida armamentista;
- doutrina e alerta;
- brinkmanship;
- dissuasão estendida como cláusula de aliança;
- os tratados como cláusulas (LTBT, TNP, SALT/ABM/INF/START, com o modo de verificação), que são do
  thread dos tratados.

## Como começa e como acaba

1. **Escada de crise** (`history-rails.pt-BR.md`): tensão, rivalidade, corrida armamentista, crise
   com exigência e prazo apoiada num casus belli, guerra. Cada degrau tem causa visível; a
   declaração seca não existe.
2. **Mobilização:** na crise, o país passa homens para o serviço pela lei de conscrição e põe a
   indústria em pedido de equipamento; a mobilização custa trabalho e confiança antes do primeiro
   tiro.
3. **Coalizão:** entra quem as cláusulas do tratado obrigam (defesa, ofensiva; "Crise e
   declaração", "Terceiros"); honrar ou trair é escolha, com preço.
4. **Exaustão medida:** `war::exhaustion` soma termos nomeados, cada um com peso em `rules.ron`:
   perdas sobre os homens em idade, mobilizados sobre os homens em idade (trabalho drenado), falta
   de bens de consumo, população ocupada, semanas de guerra, indústria destruída, gasto de guerra
   e alta de preços (a conta da guerra, acima). Vai de 0 a 1.000
   por mil, e a tela mostra cada termo.
5. **Paz negociada:** o lado que pede paz oferece parte das exigências; o outro aceita quando o
   valor esperado de continuar (o que ainda pode tomar menos o custo de mais semanas de exaustão)
   fica abaixo do que lhe é oferecido. Exigência é o que está na mesa desde a crise: território,
   reparações (dívida em moeda estrangeira, fase 4), desarmamento (limite de forças, como
   Versalhes), mudança de lei. Não há pontuação de guerra: quem ocupa o que pede e quem está mais
   exausto, com os números à vista.

## O que muda em relação ao Victoria 3

| | Victoria 3 | Between Frontiers |
|---|---|---|
| Unidade | batalhão de 1.000 homens em formação com general | elemento de 1.000 homens, navio ou avião, em formação de comando |
| Tipos | por grupo (infantaria, artilharia, cavalaria; navios leves, de linha, de apoio), com melhoria por tecnologia | 33 tipos por papel em quatro domínios, gerações por tecnologia |
| Equipamento | bens consumidos pelas casernas, sem estoque por unidade | estoque por unidade; o fogo é o equipamento que ela tem |
| Suprimento | percentual por frente, sem caminho | toneladas pelo caminho, trecho a trecho, com gargalo nomeado |
| Ar | modificador de tecnologia | domínio próprio com superioridade disputada e bombardeio estratégico |
| Mar | frotas em zonas, bloqueio de comércio | zonas, comboio, bloqueio como perda do trecho, desembarque com carga |
| Batalha | sorteio de rolagem por batalha e de modificadores do general | sem sorteio: poder com seis termos nomeados |
| Início | jogada diplomática com escalada | escada de crise com casus belli e exigência (`history-rails.pt-BR.md`) |
| Fim | pontuação de guerra e apoio à guerra | exaustão medida por termos; paz negociada pelas exigências |
| Perdas | população perde homens | perdas por idade na pirâmide, inválidos, devastação de edifícios e de transporte |

## Comparação com o Cold War Era

Contagem nas definições de `common/` do CWE no commit `8316f96` (2026-11-16). Só contagens e
sistemas; nada copiado.

| Sistema | CWE | Nós |
|---|---|---|
| Tipos de unidade | 34 em 4 grupos: 11 de infantaria, 10 de artilharia, 10 aéreos (no grupo de cavalaria), 3 de fuzileiros | 33 em 4 domínios, com gerações |
| Opções de mobilização | 24 | lei de conscrição e o que a mobilização tira do trabalho; opções viram leis e ordens de indústria |
| Guerra nuclear | decisões, ultimato nuclear, ataque nuclear e estacionamento de armas | ogiva como estoque com dissuasão na hostilidade; uso com consequência (decisão 4) |
| Guerra química e biológica | decisões próprias | não planejadas |
| Guerra limitada, guerrilha, guerra civil, paramilitares | entradas de diário | guerrilha como tipo `irregular` e movimento com território; guerra civil quando um movimento toma o Estado (fase 3) |
| Bases militares e acesso | ações diplomáticas | tratado de base e de acesso (fase 4) |
| Corrida espacial | entrada de diário e decisões | satélite como tipo estratégico; prestígio depois |

## Decisões do dono

Decididas pelo dono em 2026-11-16. A 2, a 3, a 5 e a 6 seguiram a recomendação. A 1, a 4 e a 7
vieram com leitura, que mudou o desenho.

| # | Decisão | O que vale | Fonte | Como se testa | Quanto custa manter |
|---|---|---|---|---|---|
| 1 | Controle tático | **Objetivo por frente**, sendo a frente toda a fronteira contínua com um inimigo; o segmento só luta. A **geração do exército** (2ª ou 3ª) é estado dele, com causa, e muda como a frente se reparte e anda (seção "Doutrina") | Lind et al. 1989; Lind 1985; Lind 2004; Echevarria 2005 | repartição estável de uma semana para a outra; a 3ª concentra no ponto fraco rumo ao centro de gravidade; sem rádio ou sem combustível degrada para a 2ª; reserva atrás de frente preparada impede a ruptura | baixo: um comando por frente, regra de repartição única |
| 2 | Granularidade | **Elemento como conta, divisão como formação** (cerca de 10 elementos), frota e ala no mar e no ar | recomendação | `forces.ron` de 1925 dá cerca de 580 divisões no mundo; o passo semanal cabe no orçamento do tick | baixo: formação é só agrupamento |
| 3 | Mar com zonas próprias | **Zonas grossas** (cerca de 50, das bacias e estreitos), com portos ligando estados a zonas. Feito: 63 zonas e 24 estreitos e canais (`map-pipeline.pt-BR.md`, "Zonas marítimas") | recomendação | todo porto alcança todo porto por zonas; comércio e suprimento passam pelas mesmas zonas | médio: um passo novo no gerador do mapa |
| 4 | Arma nuclear | **Estoque e dissuasão na fase 5, uso numa fatia própria no fim dela.** A dissuasão é o segundo golpe medido, obstáculo a obstáculo, e entra na escada de crise (que degrau cada lado pode subir), não no combate (seção "Arma nuclear") | Wohlstetter 1958; Brodie 1946 e 1959; Schelling (RAND, 1958–59); Kahn 1960 e a escada de 1965 via Beal 1975; tratados do Departamento de Estado | segundo golpe com e sem alerta; defesa antimíssil quebra o segundo golpe do outro; simetria | médio: o uso pede tela e regra de resposta |
| 5 | Tipos e gerações | **33 tipos com gerações**, primeira fatia com os 22 de 1925–1945 | recomendação | nunca mais de 20 tipos em uso numa década | baixo: geração nova é linha de dado |
| 6 | Passo e segmento | **Uma semana por passo, rodando por segmento** (par de estados vizinhos em guerra); o comando fica na frente | recomendação | custo por sistema no `bf-bench`: a guerra mundial de 1939 com todos os segmentos abaixo de 15 % do tick | médio: segmentos ativos por semana |
| 7 | Perdas e custo | **Mortos e inválidos por idade na pirâmide**, civis também, e a **conta da guerra** sempre à vista: gente, bens, dinheiro e dívida, produção perdida e preços (seção "A conta da guerra") | Sun Tzu, cap. II, trad. Giles 1910 | a exaustão cresce com a duração mesmo sem derrota; contrafactual de 1914–18 na pirâmide francesa quando o PR #54 entrar | baixo: uma escrita por semana de guerra |

## Telas que isso vai pedir

Cada uma nasce como painel registrado no HUD modular, com atalho no registro de comandos.

- **Forças do país:** efetivo por domínio e tipo, geração, equipamento contra o necessário,
  treino, custo semanal; quanto da indústria vai para a guerra.
- **Mobilização:** em idade, chamáveis, reservados, disponíveis; efeito no trabalho por profissão.
- **Frentes no mapa:** linha da frente, postura, objetivo e centro de gravidade, poder dos dois
  lados, o segmento de foco e os contornados.
- **Doutrina:** a geração de cada exército, a prontidão termo a termo (educação dos oficiais,
  treino, rádio, motorização, experiência, menos a cultura da ordem) e o que a degrada nesta
  semana (falta de rádio ou de combustível).
- **Repartição da frente:** por segmento, extensão, poder inimigo, puxada do objetivo, peso e
  elementos recebidos.
- **Batalha do segmento:** a decomposição do passo (número, equipamento, treino, suprimento,
  terreno, ar) dos dois lados e as perdas da semana.
- **Suprimento:** o caminho até a frente trecho a trecho, o gargalo e o preenchimento.
- **Mar:** zonas, frotas, comboios, bloqueio e perda por zona.
- **Ar:** superioridade por zona, bombardeio e o que ele destruiu.
- **Conta da guerra:** por semana e acumulada, sempre à vista no painel do país em guerra: mortos
  e inválidos por idade, civis, bens consumidos, equipamento perdido, gasto e dívida, produção
  perdida e índice de preços; a mesma conta do inimigo, até onde a inteligência alcança.
- **Exaustão e paz:** os termos da exaustão dos dois lados, as exigências na mesa e a proposta.
- **Dissuasão:** por par de potências, o segundo golpe de cada lado obstáculo a obstáculo (por
  base: silo, submarino, bombardeiro, móvel), o dano inaceitável, quem é seguro, o teto na escada
  e o risco semanal de escalada; tratados de controle de armas em vigor e sua verificação.
- **Crise:** a escada com o degrau atual, o casus belli, a exigência, o prazo e quem tomou lado.
- **Lente de guerra no mapa:** ocupação, devastação, terreno de combate.

## Forças de 1º de janeiro de 1925

`data/scenario/1925/forces.ron`, gerado por `tools/war/forces_1925.py` (fontes, licenças e regras
de leitura em `tools/war/SOURCES.md`). Contagem: 44 países, 187 linhas, das quais 31 com
`estimate` e 156 com o número impresso na fonte; 40 países com exército (5,84 milhões de homens),
27 com marinha e 20 com aviação.

- **Fonte principal:** *Armaments Year-Book* da Liga das Nações, 1º ano (1924), domínio público;
  números de 1923-1924, os mais próximos que as fontes abertas imprimem. O Hansard (respostas do
  War Office e do Air Ministry) cobre exércitos e aviações que o Year-Book não totaliza; o
  *Brassey's* de 1925 e a Wikipedia, os navios das marinhas menores e a Reichsmarine.
- **Exército inteiro como `infantry`** em 1925: a fonte dá o efetivo, não a divisão por arma; a
  artilharia e a cavalaria orgânicas estão no equipamento do elemento. Tropas coloniais entram como
  `garrison` nas colônias.
- **Estimativas:** tetos de tratado tomados como efetivo (Alemanha, Hungria, Bulgária), números de
  outro ano (Pérsia 1926, México 1920, Irlanda pela meta de 1924) e a divisão por tipo das
  aviações que só têm total (França, Estados Unidos, Itália e outras cinco), pelas parcelas das
  aviações que a fonte divide (caça 25 %, bombardeio 14 %, reconhecimento 61 %).
- **Conferido no teste:** os navios capitais retidos pelo Tratado de Washington (18 americanos,
  22 britânicos, 10 japoneses) e Versalhes (Alemanha sem aviação nem submarino).

### Dados do Correlates of War: fora do repositório

O repositório é público, e os termos do Correlates of War (correlatesofwar.org/data-sets, "Terms
and Conditions") dizem: "Users agree not to distribute the dataset to any third party without
written permission of the COW director and data host" e "Users agree to ask permission for any
dissemination, posting, or other use of the data that is not covered by the above restrictions".
Por isso, nenhum valor do COW entra no repositório, nem em dado, nem em teste, nem em doc:

- os arquivos do COW ficam na máquina, em `BF_COW_DIR`, baixados de correlatesofwar.org;
- o que se derivar deles para uso só na máquina vai para `data/local/`, que o git ignora;
- os testes que precisam do dado leem `BF_COW_DIR` e passam dizendo o que falta quando não acham
  (fora do CI);
- a doc diz o método e a fonte, sem os números.

Até 2026-11-30 o repositório trazia uma fatia do NMC (`tools/war/cow_nmc_1925.csv`) e os valores
de `milper` e `milex` nos dois arquivos, com um cabeçalho que dizia, errado, que os números do COW
eram de uso livre com citação. Saíram no PR de remoção; a história do git ainda os guarda, e
reescrevê-la é decisão do dono. Os dois arquivos voltaram ao repositório refeitos pelo *Armaments
Year-Book* da Liga (domínio público), na seção abaixo.

### Qualidade dos exércitos de 1925 (atrás de `forces_1925_quality`, desligada)

A IA8 do dono, com o desenho do orquestrador de 2026-11-28. Desligada, todo exército de 1925 entra
com o equipamento e o treino cheios. Com isso, o poder de combate é proporcional aos homens, e a
China, com 1,6 milhão no papel, pesa mais que qualquer outro exército.

| Peça | Fonte | No jogo |
|---|---|---|
| Equipamento | o gasto orçamentário com a defesa nacional do *Armaments Year-Book* da Liga (1º ano, 1924, A.37.1924.IX; documento oficial da Liga, domínio público; scan da National Library of Scotland), em dólares pela média do ano do câmbio de Nova York do *International Statistical Year-Book 1926* da Liga (1927.II.42, tabela 90, pp. 165–168), sobre os homens em serviço do `forces.ron` | a fração do equipamento de terra que cada exército tem: o gasto por homem sobre a mediana de França, Itália e Japão (601 dólares), com teto 1 e piso 0,2 (`data/scenario/1925/forces_quality.ron`, gerado por `tools/war/forces_quality_1925.py`, página por país na linha) |
| Treino | a alfabetização dos homens da metrópole, que o jogo já tem com fonte | cheio a partir de 90 %, piso 0,3. Mede o recruta, não o comando; o tempo de serviço do *Armaments Year-Book* fica como refinamento |
| Os desarmados pelos tratados de paz | Versalhes, Parte V (arts. 160, 164 e Quadro II, 171, 198); Saint-Germain, Trianon e Neuilly, partes militares | Alemanha, Áustria, Hungria e Bulgária começam com a infantaria cheia e sem blindado, aviação nem artilharia pesada: **só o estoque de 1925** |

**O que a medida é:**
- **O ano do orçamento:** o mais recente que o Year-Book dá: 1924 ou 1924–25 para a maioria, 1923–24
  para Canadá, Austrália, Nova Zelândia, Japão, Espanha e Iugoslávia, 1923 para a Suíça e o Chile.
  O de 1925–26 (o Year-Book do 2º ano) não foi achado legível. O câmbio é o do ano civil do
  orçamento.
- **As ressalvas do próprio Year-Book** (introdução, p. 8): verba bruta ou líquida, fábricas e
  estaleiros dentro ou fora do orçamento militar, funções civis da marinha. Cada linha do dado diz
  o que o seu total inclui (marinha, ar, colônias, ocupação, Marrocos, pensões ordinárias), como a
  monografia do país diz. Não dá para separar tudo: a França traz colônias, ocupação e Marrocos; a
  Espanha, Marrocos; o Reino Unido, os itens de defesa dos orçamentos civis.
- É o orçamento de defesa inteiro e o fluxo de um ano, não o estoque de material. Os países de
  frota grande e salário alto (Reino Unido, EUA, Canadá) ficam no teto; a França fica abaixo dele
  (0,73): o gasto de um ano não mede o estoque herdado da Grande Guerra.
- **A China** fica no piso: o Year-Book dá só "the most recently estimated figure is 207,000,000
  Chinese dollars" (p. 332), sem ano, e o dólar chinês não está na tabela de câmbio; com qualquer
  câmbio de meio a um dólar americano, sobre 1,6 milhão de homens, fica abaixo do piso.
- **As libras dos Domínios** (Austrália, Nova Zelândia, África do Sul) não estão na tabela de câmbio:
  usam a esterlina, marcado como estimativa.
- **O que o Year-Book não traz com orçamento** vem do *Statesman's Year-Book*, edições de 1928 e, para
  Brasil, México e Portugal, de 1923. São 17 linhas, pela mesma conta: URSS, Polônia, Romênia, Turquia,
  Grécia, Albânia, Estônia, Irlanda, Pérsia, Brasil, México, Portugal e cinco países com efetivo em
  `forces_minor.ron` (Bolívia, Colômbia, Cuba, Guatemala, Egito). A África do Sul tem linha pelo Year-Book.
  Aqui o orçamento é dividido pelo efetivo que a mesma edição dá, e não pelos homens do `forces.ron`.
- **As linhas mais fracas** (a ressalva está em cada uma, em `estimate`):
  - **URSS** (cheia): orçamento de 1927–28 no câmbio oficial, dois a três anos depois de 1925;
  - **Polônia** (0,44): orçamento de 1928–29 e efetivo de 1927. A mesma página cita 84,3 milhões de zlotys
    para 1926. Não foi usado: o efetivo não é desse ano, e o valor é um oitavo do de 1928–29;
  - **Turquia** (0,52): a libra de papel entra a "cerca de um oitavo" da de ouro, como a fonte diz;
  - **México** (cheio): efetivo nominal, que a própria fonte julga bem acima do real.
- **Sem fonte, 18 exércitos em serviço:** Letônia, Lituânia, Luxemburgo, Uruguai, Iraque, Sião, Honduras,
  El Salvador, Nicarágua, Costa Rica, Haiti, República Dominicana, Equador, Peru, Paraguai, Afeganistão,
  Nepal e Etiópia. O campo `without_source` dá a todos um só valor de desenho. Hoje ele não está escrito,
  e eles entram cheios, como antes; o valor sai da medida de 200 contra 831 ‰ (o piso e a mediana de quem
  tem fonte e não tem limite de tratado).

**O padrão de 1925 (atrás de `forces_1925_standard`, desligada; IA10 do dono, 2026-12-01).** Só a
qualidade, o atraso de 1925 some em poucos anos: a regra de paz repõe o equipamento que falta em
`replace_weeks`, comprando com o orçamento, e a sombra da IA (#388) via de novo só homens a partir
de 1931 (a razão China/Japão de 7.483 ‰, a mesma de sem a qualidade). Com a chave (e a qualidade):
- a fração de equipamento de terra de 1925 vira o padrão do exército: as compras e o depósito só
  repõem até ela (`war::forces::Standard`, lido em `needs_of` e no passo da semana);
- até ele modernizar: uma formação numa geração mais nova que a de 1925, ou o país com a pesquisa da
  doutrina (`command.doctrine_tech`) industrial, volta ao equipamento cheio;
- o que o orçamento compra além do padrão fica no depósito (a reserva de guerra);
- sem estado novo: o padrão sai do dado e das forças da data inicial, na carga.
- **Medido** (`tests/war_forces_quality.rs`, `the_standard_of_1925_holds_until_the_army_modernizes`):
  dois anos depois, o exército chinês segue abaixo de três décimos do equipamento cheio com a
  chave; sem ela, repõe mais.

**O treino melhora por classe (atrás de `training_by_class`, desligada; GV3 do dono, 2026-12-23).** Só
a qualidade, o treino baixo de 1925 dura meses: a regra da semana leva toda formação ao treino cheio
nas semanas de treino do seu tipo. Com a chave (e a qualidade), `war::training`:
- cada exército tem um **padrão**, que parte do treino de 1925. A formação de terra sobe até ele nas
  mesmas semanas de antes; quem já está acima fica como está;
- em janeiro, o padrão anda na direção de um **limite**: a alfabetização dos recrutas (20 a 24 anos,
  na metrópole) sobre 90 %, com o piso de 0,3; os homens de carreira (150 ‰ do exército de
  conscritos, o exército inteiro quando a lei é de voluntários) contam por inteiro. É por isso que o
  exército profissional de um país pouco alfabetizado, como o Raj, pode chegar ao treino cheio;
- só a **turma do ano** muda: doze meses sobre os meses de serviço (os da reserva por turmas, ou os
  da lei; 84 para voluntários);
- o **ritmo** é o orçamento militar por soldado sobre o de 1925 (a mediana de França, Itália e Japão
  na primeira semana do jogo), no máximo 1. O orçamento é medido em conjuntos de equipamento de
  infantaria por ano, a preços do próprio país, e por isso dispensa câmbio e deflator. Sem verba, a
  turma nova sai como a antiga. Recruta pior que o exército dilui o treino com qualquer verba;
- os reservistas de 1925 saem com o treino do exército deles, em vez do cheio;
- país sem exército fica no limite, e o exército herdado da metrópole traz o treino que tinha;
- save antigo com a chave ligada: o padrão começa no treino médio do exército daquele momento.

Valores de desenho, sem fonte: o orçamento de referência e o ritmo linear até ele. A guerra não
ensina: a experiência de combate segue na doutrina (`war::doctrine`).

**Os exércitos que o `forces.ron` deixa de fora (atrás de `forces_1925_minor`, desligada; ligada no perfil rd1).**
- O `forces.ron` cobre 44 dos 83 países. O *Armaments Year-Book* de 1924 não traz nenhum dos de fora
  (Bolívia, Colômbia, Costa Rica, Cuba, República Dominicana, Equador, Abissínia, Guatemala,
  Honduras, Libéria, Nepal, Nicarágua, Peru, Paraguai, El Salvador, Venezuela, Afeganistão,
  Mongólia; conferido no sumário, pp. 825–844).
- **Desde 2026-12-23, 18 países têm linha** (AE1, parte B1), só com a força permanente. Dezessete vêm do *The Statesman's
  Year-Book* (edição de 1928; Nicarágua, a de 1922), lidos na imagem da página, que cada linha cita:

  | país | homens | país | homens | país | homens |
  |---|---|---|---|---|---|
  | Afeganistão | 25.000 | Peru | 9.445 | Haiti (gendarmaria) | 2.720 |
  | Nepal | 20.000 | Equador | 8.215 | Honduras | 2.597 |
  | Egito | 13.640 | Bolívia | 8.000 | Paraguai | 2.370 |
  | Cuba | 12.559 | Colômbia | 6.386 | Nicarágua | 2.000 |
  | Guatemala (teto de tratado) | 5.200 | El Salvador | 3.000 | África do Sul | 1.506 |
  | República Dominicana (polícia nacional) | 3.000 | Costa Rica | 325 | | |

  - Islândia e Panamá não tinham exército, segundo a mesma fonte.
  - Venezuela e Libéria aparecem na fonte sem um total do exército, e ficam sem linha.
  - **Sem fonte, que não é o mesmo que sem exército:** San Marino, Mônaco, Liechtenstein, Andorra, Danzig, Tibete, Butão,
    Hejaz, Nejd, Iêmen, Omã, Kuwait, Transjordânia, Terra Nova, Sarre, Mongólia e Tuva.
  - Reserva, milícia e irregulares ficam de fora. Medida em 60 anos com cinco sementes: a regra não passou no
    critério de população e segue desligada ([calibração da guerra](calibration-war.pt-BR.md), "Medidas de
    2026-12-23").
- A Etiópia tem fonte própria: a Guarda Imperial, 5 mil homens (Ayele, *The
  Ethiopian Army*, 2014, p. 6, via Wikipédia), marcada como estimativa; as levas dos ras ficam para
  quando houver reserva que a IA convoca.
- **O que está abaixo foi medido com o dado antigo,** tirado do Correlates of War e removido
  (ver "Dados do Correlates of War"): 19 exércitos pelo pessoal militar do COW.
- **Medido** (`bf-bench`, 101 anos, ligada contra desligada no mesmo código):
  - população e PIB do mundo ficam dentro de ±0,8 % em todas as datas;
  - contra a faixa do `17782c29`, a ligada sai em 1925 e 1935 (36 de 166 territórios na população
    em 1925), porque os soldados novos saem da população no primeiro ano e a faixa não tem ruído
    no começo; de 1975 em diante sai de 2 a 13 de 166;
  - **a Etiópia desaba:** os seus soldados de 1925 (o número do COW) triplicam com a regra de
    paz até 2000. O PIB cai a 14 % do da desligada em 2000 e a 9 % em 2024, e a
    população a 68 %. Os outros ficam perto: Afeganistão +3 %, Nepal −4 %, Peru −2 %, Colômbia
    +26 % em 2000. **Antes de ligar, falta entender a Etiópia** (o mecanismo e o número do COW).
  - **A Etiópia, examinada (2026-11-28, leitura e medida):**
    - **O número:** o do COW é grande para a Etiópia. A segunda fonte aponta um exército permanente muito menor:
      a Guarda Imperial com 5 mil homens em 1928 (Ayele, *The Ethiopian Army*, 2014, p. 6, via
      Wikipédia) e, em 1935, 40 mil regulares e 500 mil irregulares (jornais de 1934–35, via
      Wikipédia). O Armaments Year-Book de 1924 não traz a Abissínia. O número do COW parece
      contar as levas dos ras. **Adotado:** 5 mil permanentes, marcados como estimativa, com as
      duas fontes (`OVERRIDES` de `forces_minor_1925.py`). As levas ficam anotadas para quando
      houver reserva que a IA convoca; nenhuma regra de reserva foi inventada aqui.
    - **O mecanismo:**
      - a regra de paz mantém a parcela de 1925 da população em armas, e o exército triplica;
      - o exército toma 1,9 % de todos os empregados em toda década, e a folha sobe cerca de 3
        pontos do PIB;
      - a compra de bens do Estado cai de 11,7 % para 6,5 % do PIB;
      - o setor não agrícola para (0,53 contra 0,64 em 1995), e o PIB por cabeça fica em torno de
        830 de 1955 a 2024, contra 6.149 sem a chave.
    - **Com `ai_budget` junto:** a compra de bens volta a 10–11 % do PIB, mas o PIB por cabeça
      cai ainda assim (692 em 2024). O desvio do orçamento não explica tudo.
    - **A mão de obra, lida no código:** não é ela. Em paz o soldado sai dos camponeses do
      estado, e dos trabalhadores só quando os camponeses acabam
      (`econ::monthly`, contratação do Estado; `war::station_soldiers` no começo). Os soldados são
      repartidos pela população de cada estado (`war::place_soldiers`). Num país agrário, os
      camponeses sobram.
    - **A moeda também não é** (corrigido: uma leitura anterior multiplicou por 100 a série de
      inflação, que já vem em por cento). A Etiópia ligada tem deflação leve, de −2,4 % ao ano
      no pior momento (1954–55); a desligada fica entre −0,7 % e +1,7 %.
    - **Com os 5 mil permanentes** (101 anos, chave ligada): a Etiópia **desaba igual** (PIB por
      cabeça 746 contra 6.149 em 2024, população 64 %), com 5,8 mil soldados em 1935 e 22 mil em
      2024. O tamanho do exército não é a causa; ter forças, sim. O próximo suspeito é o que muda
      quando o país ganha forças: as encomendas de equipamento sem fabricante e a compra militar.
      O mundo fica dentro de ±0,3 % em 1975, 2000 e 2024.
    - **Onde diverge (diagnóstico ano a ano, `forces_1925_minor::ethiopia_year_by_year`, com e sem
      os 5 mil soldados):** até 1941 as duas rodadas andam juntas. Depois:

      | Ano | Poupança à espera (% do PIB) | Taxa dos títulos | Dívida (% do PIB) | Obras privadas na fila | Níveis fora da agricultura |
      |---|---|---|---|---|---|
      | 1944 | 15,5 → 18,2 | 3,5 → 3,1 | 26,9 → 28,0 | 182 → 200 | 3.755 → 3.961 |
      | 1948 | 15,6 → 27,9 | 3,4 → 2,9 | 21,9 → 29,4 | 223 → 275 | 4.592 → 4.626 |
      | 1952 | 13,3 → 40,6 | 2,8 → 2,1 | 16,6 → 32,0 | 248 → 239 | 5.910 → 5.232 |
      | 1955 | 12,2 → 68,7 | 2,1 → 0,1 | 17,4 → 45,3 | 290 → 82 | 6.971 → 5.451 |
      | 1960 | 17,4 → 85,6 | 2,8 → 0,9 | 22,4 → 53,6 | 226 → 113 | 8.804 → 5.667 |

      - **Não é a dívida tirando a poupança do investimento; é o contrário:** a poupança sobra e
        não vira obra. A taxa cai a zero, a fila privada encolhe, e a indústria para (o emprego
        na indústria fica em 376–470 mil contra 382 mil a 1,1 milhão sem forças).
      - O fundo não é o limite (`Investment`: as obras com retorno positivo, da maior para a
        menor, até `MAX_BUILDS`). Faltam obras que rendam.
      - **Próxima medida, ainda não feita:** o retorno das obras candidatas e para onde vai a
        compra militar (indústria do país ou importação). Com forças, o teto militar (cerca de
        5 % do PIB) compra bens militares que a Etiópia não faz. Se essa demanda sai do país, a
        indústria local perde mercado, e o retorno das obras cai.
    - **Os outros pobres do #420 não repetem o caso:** em 2000, o PIB com a chave fica a 103 % do
      desligado no Afeganistão, 96 % no Nepal e 157 % na Libéria.
    - **República Dominicana e Honduras:** a inflação fica entre 0,4 % e 3,9 % nas duas rodadas.
      A diferença de PIB (−26 % e −28 % numa década) não é crise de preços; ainda sem causa
      lida, fica anotada com a da Etiópia.
    - **Os outros 18:** só Afeganistão (11,7 por mil) e Mongólia (11,6 por mil) passam de 1 % da
      população em armas, e nenhum dos dois desaba. Quedas acima de 20 % em alguma década:
      Etiópia (até 9 %), República Dominicana (74 % em 1991) e Honduras (72 % em 2014). O resto
      fica entre −18 % e +71 %.
    - **O mundo** com as duas chaves: PIB −6 % em 1975, −12 % em 2000, −11 % em 2024 (a IA5).
  - **a sombra (#388), com a chave:** as exigências passam de 61 a 75, e os pares barrados por
    poder de 25 a 23. Entram Nicarágua → Honduras (11 exigências, e a **primeira guerra** do século
    na sombra, nos anos 2020), Bolívia → Paraguai, Guatemala → Honduras e Peru → Colômbia.

**Depois de 1925** o país encomenda qualquer tipo, como os outros. O que falta, numa fatia com save,
é o teto contar como cláusula do tratado:
- `ArmsCategory` ganha blindado, aviação, artilharia pesada e submarino;
- Saint-Germain, Trianon e Neuilly ganham os seus tetos;
- passar do teto é quebra da cláusula, com causa e reputação;
- o teto cai quando o tratado é denunciado (o rearmamento alemão de 1935 como decisão do jogador).

**Depois de 1925** o país encomenda qualquer tipo, como os outros. O teto como cláusula do tratado
tem desenho e perguntas na seção "Limites de armas por tipo nos tratados", abaixo.

### Limites de armas por tipo nos tratados (desenho; perguntas ao dono)

**O que existe hoje:**
- a cláusula `arms_limit` (`ClauseKind::ArmsLimit`) leva tetos por parte em três categorias
  (`ArmsCategory`): homens em armas, tonelagem de encouraçados e tonelagem de porta-aviões;
- os dados de 1925 têm Versalhes (Alemanha, 100 mil homens, art. 160) e Washington (tonelagem de
  encouraçados e porta-aviões dos cinco, arts. IV e VII);
- Saint-Germain, Trianon e Neuilly entram com a cláusula vazia ("não lido do texto");
- a IA respeita os tetos ao encomendar (`ai_orders::caps`);
- o jogador pode passar do teto sem nada acontecer: nenhum teste mensal lê a cláusula. A seção 9
  de `treaties.pt-BR.md` já diz que frota acima do limite é quebra; falta o teste.

**A conferência que a fatia deve passar** (os textos dos tratados; artigos a ler na fatia, não
números de memória):

| Tratado | O que limita | Onde |
|---|---|---|
| Versalhes (1919) | 100 mil homens; nada de tanques nem carros blindados; nada de aviação militar; nada de submarinos; frota de 6 encouraçados, 6 cruzadores leves, 12 contratorpedeiros, 12 torpedeiros; artilharia por calibre e número | arts. 160, 171, 198, 191, 181; a artilharia na tabela anexa ao art. 164 |
| Saint-Germain (1919), Trianon (1920), Neuilly (1919) | exército de Áustria, Hungria e Bulgária (30, 35 e 20 mil, pelo que o `forces.ron` cita via Hansard de 1924) e as mesmas proibições de armas | a ler nos artigos da parte militar de cada um |
| Washington (1922) | tonelagem de encouraçados e porta-aviões, por parte; deslocamento e calibre por navio; submarinos sem teto (a França recusou) | arts. IV, V, VI, VII |

A conferência do jogo é a Alemanha de 1925: com os tipos novos, ela começa dentro do teto (sem
tanque, avião nem submarino no `forces.ron`), e uma encomenda de tanques do jogador alemão passa
do teto.

**Perguntas ao dono** (recomendada primeiro):

| # | Pergunta | Recomendada | Alternativa |
|---|---|---|---|
| AL1 | Que tipos entram? | blindados (os tipos `armor` e `mechanized`), aviação militar (todo tipo do domínio aéreo), artilharia pesada e submarinos (`submarine` e `missile_submarine`), além dos três de hoje | só os que Versalhes proíbe de todo (blindado, aviação, submarino), sem a artilharia por calibre |
| AL2 | Em que unidade se mede o teto? | na unidade do tratado (tanques, aviões, canhões, submarinos, tonelagem), convertida pelo catálogo do jogo, com a conversão no dado | em elementos do jogo (formações), mais simples mas sem a página do tratado |
| AL3 | O que é a quebra? | passar do teto com as forças em serviço; a encomenda que passaria do teto pede confirmação, como decisão rara (dois passos, ponto de restauração). Honrar é o padrão: sem confirmar, a encomenda fica dentro do teto | a quebra já na encomenda, antes de a força existir |
| AL4 | Quanto custa? | as duas reputações (de segurança e geral), pelo valor da cláusula; os outros signatários ganham causa; o lado prejudicado pode suspender o que dava em troca (seção 9 dos tratados) | só a reputação de segurança |
| AL5 | Rearmar em segredo (a Reichswehr negra, Lipetsk)? | não nesta fatia: a quebra é vista na hora | a quebra fica oculta até uma inspeção ou um serviço de informação a achar |
| AL6 | Denunciar o tratado (a Alemanha de 1935)? | decisão do jogador nas Agendas: o teto cai na hora, e a denúncia sem o prazo do acordo custa como uma quebra da cláusula inteira | a denúncia só pelo prazo e aviso do acordo, sem custo |
| AL7 | E a IA? | a IA honra (como hoje nas encomendas) até a fase da IA decidir pela conta, como na IA4 | a IA quebra pela conta já nesta fatia |

**O que dá para fazer antes da resposta** (atrás de chave desligada; a decisão de quebrar e a
denúncia, que dependem de AL3, AL4 e AL6, esperam):
- `ArmsCategory` ganha as categorias novas no fim do enum (o índice das antigas não muda);
- a medida do que cada país tem em cada categoria, para a tela e para o teste;
- Versalhes ganha as proibições (zero blindado, zero aviação, zero submarino), com a chave ligada;
- a IA passa a respeitar os tetos novos nas encomendas.

Feito assim (chave `arms_by_type`, desligada; **save 56**; o dono
respondeu AL1–AL4, AL6 e AL7 pela recomendada e a AL5 pela alternativa, que vem numa fatia
seguinte, empilhada):
- **Categorias (AL1):** `Armor` (tipos `armor` e `mechanized`), `Aircraft` (todo tipo aéreo),
  `Submarines` (`submarine`, `missile_submarine`) e `Artillery` (o tipo `artillery`; o jogo não tem
  calibre, então o teto conta todo canhão do tipo), no fim de `ArmsCategory`.
- **Unidade (AL2):** o teto por tipo está na unidade do tratado (tanques, aviões, submarinos,
  canhões); `data/military/arms.ron` diz quantas unidades há num elemento do catálogo. **Valores de
  desenho:** um elemento aéreo é um avião (10 homens), um de submarino é um barco; um de blindados
  (1.000 homens) é um batalhão, tomado como 50 tanques; um de artilharia, 24 canhões.
- **Versalhes no dado:** zero tanque, avião e submarino para a Alemanha (arts. 171, 198, 191).
  **A artilharia fica sem teto:** o número de canhões da Tabela II anexa ao art. 164 não está no
  texto do Avalon (`avalon.law.yale.edu/imt/partv.asp` traz o art. 164, mas não a tabela); entra
  quando houver página. Desligada, a carga tira os tetos por tipo, e os tratados ficam como antes.
- **A quebra (AL3):** é ter em serviço mais do que o teto. Honrar é o padrão: a encomenda do
  jogador que passaria do teto é cortada nele (`war::arms::cut_orders`), a não ser que ele tenha
  confirmado que o país passa daquele teto (`GameCommand::AllowArmsBreach`, o segundo passo de uma
  decisão rara, com ponto de restauração). A confirmação vale até o fim da partida.
- **O custo (AL4):** cada mês com forças acima do teto é uma quebra da cláusula
  (`TreatyState::record_breach`, `TestFailed`): as duas reputações pelo valor da cláusula, uma
  causa para cada outro signatário, que pode suspender o que dava em troca (seção 9 dos tratados).
  O valor de um mês é um milésimo do PIB do ano anterior de quem quebra (**valor de desenho**,
  `breach_per_mille`).
- **A denúncia (AL6):** `GameCommand::DenounceArms`, uma decisão rara das Agendas em dois passos
  com ponto de restauração: os tetos por tipo que o país dá naquele acordo caem na hora, e cada
  cláusula conta como quebrada inteira, valendo doze meses acima do teto (`Denounced`). O teto de
  homens fica. A denúncia pelo prazo do acordo, sem custo, segue o `Denounce` de antes.
- **A IA (AL7):** honra; a encomenda corta no teto por tipo, convertido em elementos.
- **O que a tela precisa ler** (interface 2):
  - o teto e o que o país tem, na unidade do tratado: `war::ai_orders::caps` e
    `war::arms::held` (com `ArmsRules::units` para converter);
  - na encomenda (`OrderForces`) de um tipo com teto que passaria dele: a confirmação em dois
    passos que manda `AllowArmsBreach` antes da encomenda; sem ela, mostrar que a encomenda será
    cortada no teto;
  - as categorias já confirmadas: `GameWorld::arms.allowed`;
  - nas Agendas, a denúncia por acordo (`DenounceArms`), com o custo (doze milésimos do PIB por
    cláusula) e o aviso de que o teto de homens fica;
  - as quebras e causas: `TreatyState::breaches` e `causes`, como as outras.
- **Medido** (`tests/arms_by_type.rs`): a Alemanha de 1925 começa dentro das proibições, e a IA
  alemã não encomenda nenhum dos três; a encomenda de tanques da Alemanha jogada é cortada a zero,
  e com a confirmação fica; um batalhão de tanques em serviço quebra a cláusula, valendo um
  milésimo do PIB; a denúncia tira os tetos por tipo, deixa o de homens e registra a quebra.
- **A AL5 (segredo), feita** (chave `arms_secret`, desligada, com `arms_by_type`; o dono respondeu
  AL8 pela recomendada, AL9 pela alternativa e AL10 pela recomendada em 2026-12-01; **save 58**;
  comando 62 `ConcealArmsBreach`):
  - **em segredo:** na confirmação da encomenda acima do teto, a terceira escolha
    (`ConcealArmsBreach`) passa do teto sem quebra pública; o país entra em `GameWorld::arms.secret`;
  - **o indício (AL8):** cada mês acima do teto, em segredo, soma `evidence_per_element` (20 por
    mil) por elemento acima do teto, até 1.000; quando a quebra acaba, ele cai `1/fade_months` (24)
    por mês (`arms.evidence`: país, categoria, indício por mil, meses escondido);
  - **a descoberta (AL8):** a chance do mês é o indício vezes `found_per_mille` (50 por mil a
    indício cheio), dez vezes maior (`inspection_factor`) enquanto trabalha a comissão de controle
    do acordo: a de Versalhes até 31/1/1927 (Hansard, HC Deb 28/7/1927, vol 209, col. 1502W: "the
    withdrawal of the Allied Military Commission of Control on the 31st January"; a investigação
    passa ao Conselho da Liga pelo art. 213). A Wikipédia dá 28/2/1927, sem fonte aberta; fica o
    Hansard. Sorteio determinístico por país, categoria e semana. Descoberta, é uma quebra pública
    (`TestFailed`) que vale os meses escondidos (as duas reputações, causa aos outros signatários,
    pela AL4), e o país sai da lista secreta: daí em diante, cada mês acima é quebra, como às
    claras;
  - **a suspeita (AL9, alternativa):** com o indício acima de `suspicion` (300 por mil), as outras
    partes do acordo desconfiam (`arms.suspected`: quem, de quem); a suspeita entra nas relações
    como parte de uma causa (`relations.ron`, `suspicion`, 300 por mil do termo de causas), sem a
    reputação nem a causa inteira;
  - **AL10, fabricar fora, feita** (chave `arms_abroad`, desligada, com `arms_secret`; o dono
    respondeu "recomendadas" em 2026-12-02; **save 63**, comando 65 `ArmsAbroad`):
    - **a cláusula:** `ClauseKind::MilitaryCooperation` (`military_cooperation`). Quem dá deixa
      quem recebe fabricar e testar armas e treinar homens no seu território, como a URSS deu à
      Alemanha depois de Rapallo: Lipetsk (aviação, 1925–1933), Kama (blindados, 1926–1933) e Tomka
      (gás, 1928–1933). Entra pela mesa de negociação; não há acordo assim no dado de 1925;
    - **a ordem:** `ArmsAbroad { tag, host }` manda as quebras secretas do país ao território de
      `host`, ou as traz de volta com `None`. Ela é recusada sem a cláusula em vigor, dada por
      `host` a `tag`. Onde fica: `GameWorld::arms_abroad`;
    - **o indício cresce num terço:** cada mês, a quebra fora soma 333 por mil do indício que
      somaria em casa (`secret.abroad.evidence_per_mille`, VALOR DE PROJETO). Só vale se o
      anfitrião não for parte do acordo quebrado; a URSS não assinou Versalhes;
    - **sem mudança:** a chance de descoberta, a comissão de controle e a suspeita seguem a AL8 e a
      AL9;
    - **medido** (`tests/arms_abroad.rs`): os cinco elementos de blindados da Alemanha deixam 100
      por mil de indício por mês em casa e 33,3 na URSS. Com a chance do dado e a comissão até
      janeiro de 1927, a descoberta vem em julho de 1925 em casa e em setembro de 1925 fora;
    - **sem a AL11:** a comissão de controle multiplica a chance mesmo com a quebra fora da
      Alemanha. Na história, ela não via a Rússia, e o segredo só caiu pela imprensa (*Manchester
      Guardian*, 3/12/1926). A AL11, abaixo, separa a comissão por território;
    - **a tela** (interface 2): a linha do anfitrião na encomenda em segredo, ainda sem tela
      (`player_commands`, exceção);
  - **AL11, a comissão só vê o próprio território, feita** (chave `commission_territory`,
    desligada, com `arms_abroad`; o dono, "recomendadas", 2026-12-03):
    - **a regra:** a comissão de controle inspeciona só o território do país. A quebra guardada
      fora, nas condições da AL10, é achada só pela informação dos outros, sem o fator 10
      (`inspection_factor`). Em casa nada muda. O dado guarda a marca em
      `secret.abroad.commission_blind`, posta pela chave e nunca lida do arquivo;
    - **medido** (`tests/commission_territory.rs`): os blindados da Alemanha na URSS, com a chance
      do dado e o indício de cada mês, têm 99,8 % de chance de serem achados até o fim de janeiro de
      1927 sem a chave e 42,2 % com ela. Na semente do teste, a descoberta cai em setembro de 1925
      nos dois casos: o sorteio daquele mês foi 6.564 por milhão, abaixo das duas chances;
    - **dependência anotada:** sem a comissão, o segredo ainda cai pela informação na chance da
      AL8. A imprensa (o *Manchester Guardian*) não é um canal à parte;
    - **a tela** (interface 2, print 393): na encomenda, com a quebra fora, a chance do mês sai sem
      o fator da comissão e diz que ela só inspeciona o próprio país; a nota do lugar deixa de
      dizer que a comissão segue igual. Sem a chave, nada muda;
  - **a IA** segue a AL7: honra os tetos, não rearma em segredo;
  - **valores de desenho:** os cinco números do segredo e o peso da suspeita;
  - **contexto, sem regra:** o anúncio alemão de 16/3/1935, serviço obrigatório e "12 army corps
    of 36 divisions" (FRUS 1935, vol. II, doc. 229, p. 296, deduzida do marcador [Page 297]);
    Lipetsk (1925–1933) e Kazan (1929–1933), Bundesarchiv, galeria "Lipezk – Die geheime
    Fliegerschule…";
  - **o que a tela precisa ler** (interface 2): `arms.secret` (o que o jogador esconde),
    `arms.evidence` (indício e meses, com a chance do mês: indício × `found_per_mille`, ×10 com
    comissão), `arms.suspected` (a suspeita, para a tela e o atalho, como o dono pediu) e as
    quebras quando descobertas;
  - **medido** (`tests/arms_by_type.rs`, `a_secret_breach_leaves_evidence_until_it_is_found`):
    a Alemanha jogada com cinco elementos de blindados acima da proibição; às claras, a quebra vem
    no primeiro mês; em segredo, as sete outras partes de Versalhes desconfiam no terceiro mês, e a
    comissão descobre em julho de 1925, uma quebra que vale sete meses; daí em diante, uma quebra
    por mês.

- **O teto na conversão (TC1 e TC1a), feito** (chave `caps_bind_conversions`, desligada, com
  `arms_by_type`; o dono respondeu as duas pela recomendada; o save não muda):
  - **o problema:** a composição das forças (`war::composition`) converte todo janeiro um pouco da
    infantaria em tropa motorizada e blindada, sem olhar teto nenhum. A Alemanha passava do zero
    de Versalhes em março de 1925 sem ninguém ter decidido, também com jogador;
  - **a regra** (`war::arms::CapRoom`), para todo país: a conversão nova cabe no que falta para o
    teto, contando o que está em serviço, na fila de encomendas e em conversão. O que não cabe fica
    infantaria, e o dinheiro sobra no orçamento militar. A modernização segue o mesmo teto quando
    a geração seguinte passa a contar nele (a infantaria que troca o caminhão pelo transporte
    blindado);
  - **passar do teto é decisão:** a categoria que o governo confirmou, às claras
    (`AllowArmsBreach`) ou em segredo (`ConcealArmsBreach`), converte como antes, e a quebra ou o
    indício seguem as regras de cima;
  - **teto que passa a valer no meio de uma conversão:** ela para no que já entregou. O que já está
    em serviço acima do teto continua contando como quebra; desarmar o excedente é outra regra;
  - **caminhão não é blindado (TC1a):** um tipo de terra só conta como blindado nas gerações com
    `armored_vehicles` no equipamento (`war::ai_orders::category_at`). A infantaria motorizada de
    1925, em caminhões, fica livre;
  - **falta conhecida:** a IA honra (AL7), então a Alemanha da IA não rearma em segredo, como a
    da história fez; o teto de homens (100 mil) ainda não é lido por nenhuma regra;
  - **testes:** `tests/caps_bind_conversions.rs`.

**Medido** (`tests/war_forces_quality.rs`): poder de combate de terra de 1925 (fogo do equipamento
vezes treino), em % do maior.

| | 1º | 2º | 3º | 4º | 5º | 6º | 7º | 8º | 9º | 10º |
|---|---|---|---|---|---|---|---|---|---|---|
| desligada | China 100 | França 44 | URSS 33 | Polônia 17 | Itália 16 | Japão 15 | Espanha 14 | Índia 13 | Holanda 11 | Reino Unido 10 |
| ligada | França 100 | URSS 54 | Japão 46 | Polônia 42 | Itália 41 | Espanha 31 | Reino Unido 30 | EUA 26 | Tchecoslováquia 24 | Alemanha 20 |

- Medido com o dado do *Armaments Year-Book* (a China fica em 11º, 19). A medida é
  de antes das linhas do *Statesman's Year-Book*: nela, URSS e Polônia ainda entram cheias.
- Ligada, a régua separa o que se esperava: a França é o maior exército da Europa; a URSS e a
  Polônia ficam altas porque entravam cheias (hoje a Polônia tem 0,44); Japão e Itália vêm
  depois; a China cai de 1º para 11º.
- A Espanha (31) fica alta: o gasto da guerra do Marrocos entra como equipamento.
- **China contra Japão:** desligada, a China tem 6,7 vezes o poder do Japão; ligada, 0,41. Com a
  regra de quem cede (W3), o Japão deixa de ceder a Manchúria por ser menor em homens.

### Lacunas

- **Reserva e milícia:** entraram Suíça, Estados Unidos, Reino Unido, Canadá e Austrália (5
  linhas, a australiana estimada pelo estabelecimento). Falta a África do Sul, sem número no
  Year-Book, e a reserva dos exércitos de conscrição do continente: o Year-Book de 1924 não a
  totaliza.
- Sem número em fonte aberta: exército de Egito, Peru, Colômbia, Venezuela, Uruguai, Bolívia,
  Paraguai, Equador, Cuba, Sião, Afeganistão e Etiópia; aviação de URSS, Polônia, Romênia,
  Bélgica, Turquia, Brasil e Argentina; destróieres alemães.
- O *Armaments Year-Book* de 1925-26 daria números de 1924-25 e a divisão por arma; não foi achado
  em scan aberto.

### Helicóptero (atrás de `helicopter`, desligada)

- **Tecnologia `helicopter`:** demonstrada em 1936 e industrial em 1942. O Focke-Achgelis Fw 61
  voou em 1936 e "is considered to be the world's first practical helicopter"; o Flettner foi
  "produced for military use between 1942 and 1945"; o Sikorsky R-4 foi o primeiro helicóptero de
  série (ASME, "VS-300 Helicopter (1939)", National Historic Engineering Landmark 95, 1984, p. 2).
  Custo 99, **valor de desenho** (dentro da faixa da era 1, sem a conversão por cabeça); sem
  produtividade, para não mexer nas somas calibradas dos grupos.
- **Quem pede:** o tipo `helicopter` pede `helicopter`; o assalto aéreo do `airborne` pede
  `helicopter` e `gas_turbine` juntos, porque o assalto aéreo em massa veio com a turbina, e o
  helicóptero a turbina (Alouette II, 1955–1956) não tem fonte com página.
- **Desligada:** a árvore não tem `helicopter`, e os dois pedem `gas_turbine`, como antes
  (`war::load`).
- **Medido, com a regra ligada** (`helicopter::who_flies_helicopters_and_when`):
  - o primeiro a industrializar é os EUA, em 1940 (a história: 1942); a Alemanha em 1942, o Reino
    Unido em 1944, a China e a URSS em 1946, o Japão em 1947, a França e a Itália em 1948;
  - 73 países são industriais no helicóptero em 1970; a turbina a gás chega a cada um 7 a 11 anos
    depois, então o helicóptero voa de 1940 a 1949 onde antes só voava com a turbina;
  - a série de 101 anos sai da faixa um pouco acima do acaso em algumas décadas (até 10 de 166
    territórios, 6 %, contra 5 % por acaso): a tecnologia nova toma pesquisa de outras.

## Dependências de outros donos

Funções que faltam e que a guerra lê, mas que pertencem a outro sistema (anotadas em 2026-11-19, na ordem do orquestrador):
- **Apoio ao movimento por comunidade** (independência): `support[unidade][comunidade]`, que sai da causa medida por comunidade, da distância de cultura e religião e da organização. Lido pela mobilização, pelos irregulares e pelas forças locais (GC6). A medida de 2026-11-19 mostrou que trocar isso por regra de religião ou de cultura erra na Argélia (berberes), na Malásia (chineses) e com os harkis. Desenho em `borders.pt-BR.md`, seção 12 (decisões CM1 a CM5 com o dono).
- **Mineração e descoberta de urânio que respondem ao preço e à compra do Estado** (economia), no lugar da descoberta com data marcada.
- **IA estratégica, fase 6:**
  - a "Europa como refém";
  - a razão de forças no teatro (variante b da N10);
  - terceiros chamados à guerra colonial pelos acordos;
  - o orçamento militar que acompanha a ameaça;
  - o risco semanal de escalada e o custo de reputação do teste.
- **Expurgos** (eventos, fase 7).
- **Reassentamento** (GC7): espera a decisão do dono.

## Pedidos a outros arquivos

Nada disto foi acrescentado aqui: muda o hash da economia ou da árvore e colide com outros
trabalhos.

- **Bens (`goods.ron`):** `missiles` (míssil guiado e de cruzeiro, hoje coberto por `artillery` e
  `electronic_components`; **não feito**, decidido em 2026-11-24: um bem próprio com fábrica e
  métodos mexe na economia e no hash de 1925, e as gerações com míssil já pedem os bens que o
  míssil gasta), `nuclear_warheads` (hoje `nuclear_fuel` mais `explosives`),
  `military_trucks` (hoje `automobiles`), `military_electronics` (radar, sonar, guerra eletrônica;
  hoje `electronic_components`), `satellites` (hoje `electronic_components` e `machinery`).
- **Tecnologias (`technologies.ron`):** `helicopter`, **feito** atrás da chave `helicopter`
  (seção "Helicóptero" abaixo), `sonar` (as gerações antissubmarino usam `radar`), `amphibious_warfare` (o
  `transport` não tem geração de desembarque), `airborne_forces` (o `airborne` usa
  `stressed_skin_aircraft`), `aerial_refueling`.
- **Não feitos, decididos em 2026-11-24:** o míssil tático balístico (Scud, Lance): a artilharia
  com `precision_guided_munitions` cobre o papel no combate de terra. O míssil de cruzeiro como
  vetor nuclear próprio também não se faz: a sobrevivência que ele dá ao bombardeiro é dado da
  geração `cruise_missile` do `strategic_bomber`.
- **Mapa:** feito. Terreno por estado (`map-pipeline.pt-BR.md`, "Terreno") e zonas marítimas
  (decisão 3).
- **Política:** grupo de leis de serviço militar com idade (hoje a idade fica em `rules.ron`);
  movimento de resistência à ocupação.

## Calibração prevista

### Antes de ligar: o roteiro da rodada de calibração

A ordem do dono é funcionalidade, otimização, calibração. As funções da guerra entram atrás das
suas chaves, desligadas; nenhuma calibração começa antes da rodada própria. Ela segue esta ordem,
e nenhuma chave liga antes de a anterior estar medida contra a faixa.

**O que já está medido.** A rodada de 101 anos com `war` e `crisis` ligadas (main `abd15c5`):
- nenhuma guerra começa: a IA não exige nem declara (fase 6);
- o mundo fica dentro do ruído da faixa (população, PIB, alfabetização);
- o gasto militar sobre o PIB sobe a 8 a 13 % em 2000, pelo teto do orçamento (item 1 abaixo).

**A ordem:**
1. **O orçamento militar em paz** (detalhe abaixo): o teto contra 1 a 3 % do PIB nos anos 1930.
   Depois dele, a `share` da encomenda da IA (item 11) sai de 0.
2. **A terceira geração alemã** (detalhe abaixo): rádio e `armored_warfare`; reabre
   `front_pace::france_1940_in_weeks`.
3. **Os dados das forças de 1925:** a reserva treinada dos países de conscrição (França, Itália,
   Polônia, URSS, Japão sem linha de reserva; seção "Reserva por coorte") e a cavalaria, que não
   existe nas forças de 1925 (o teste da Polônia contra a Tchecoslováquia a põe à mão).
4. **`mobile_share`** (item 12), **valor de desenho**: medir a concentração contra 1939–1940 depois
   da terceira geração.
5. **A reserva por coorte** (`reserve_cohorts`): `training_loss` e `reserve_years` são valores de
   desenho; a classe é o exército de terra sobre o prazo e dá a França em 7,07 milhões em 1939
   contra 4,56 (falta a parcela de conscritos, com página); a conferência mede, não fixa.
6. **O ritmo da frente:** a Polônia de 1939 a 210 km por semana, fora da faixa de 60 a 200 (teste
   ignorado com o motivo).
7. **O helicóptero e a pesquisa** (`helicopter`, #375): com a tecnologia ligada, a série de 101
   anos sai da faixa até 10 de 166 territórios (6 %) em algumas décadas, contra no máximo 3
   desligada: a tecnologia nova toma pesquisa das outras. Medir de novo com o custo de pesquisa
   calibrado da árvore.

**As duas que seguram o PR de ligar a guerra** (o orquestrador, 2026-11-23):
1. **O tamanho do orçamento militar em paz.** O teto dá 5 a 7% do PIB, contra 1 a 3% reais nos
   anos 1930 (Eloranta, 2017, p. 122, tabela 2). A encomenda da IA (item 11) fica em `share` 0
   até ele ser recalibrado (seção "A IA encomenda navios e aviões").
2. **A Alemanha não chega à terceira geração até 1940.** A prontidão fica em ~450 a 480, contra
   650 (seção "Geração do exército").
   - O rádio é lento: a troca de geração do equipamento leva a Alemanha a 0,13 em 1941.
   - `armored_warfare` ainda está em Ciência em 1939; na história era industrial em 1936.
   - Sem isso, a França de 1940 não rompe (`front_pace::france_1940_in_weeks` ignorado com esse
     motivo).

- Manter as forças de 1925 custa, por semana, uma parcela do produto da indústria bélica de 1925 e
  do orçamento militar da ordem dos anos 1920 (2 a 5 % do PIB nas potências): o teste confere a
  ordem de grandeza quando o orçamento militar existir.
- A Primeira Guerra Mundial como teste de regressão: com as forças e a indústria de 1914 (não
  temos o cenário), as frentes do oeste param pela razão de poder perto de 1. Fica como referência
  qualitativa: a frente estática nasce da defesa em terreno preparado e do suprimento por
  ferrovia, não de uma regra de "trincheira".

## Forças em paz (no tick, fatia A)

O passo 1 da lista abaixo, e parte dos passos 2 e 3, já rodam. Código em `war/state.rs` e
`war/system.rs`; regras trocáveis em `data/military/peace.ron`.

**Estado salvo.** `GameWorld::war` guarda as formações de cada país: tipo, geração, elementos,
equipamento que tem, treino, colonial ou não, e se é de reservistas chamados. Guarda também a
reserva, a parcela do exército de paz e os pedidos da semana. O estado sai de `forces.ron` na
partida. Um save de antes das forças carrega: o `world.war` é o último campo, e o snapshot mais
curto é completado com listas vazias (`game::decode_world`). Sem forças, o estado não entra no hash.

**Sistema `forces`** (semanal, segunda-feira, antes da economia):
1. credita o que o Estado comprou na semana anterior ao equipamento que falta, a cada formação
   pelo quanto lhe falta;
2. sobe o treino e desgasta o equipamento;
3. chama a reserva ou a manda para casa;
4. uma vez por ano, ajusta o exército de paz;
5. grava os pedidos da semana;
6. no começo do mês, reparte os soldados pelas regiões.

| Peça | Como é na vida real | No jogo | Muda a simulação? |
|---|---|---|---|
| Soldados nos pops | o exército tira homens do trabalho; quem sai do serviço volta à profissão | os soldados de cada região são os homens das formações (decisão 1), repartidos pela população: os coloniais nas colônias, o resto na metrópole. O `Labour` contrata e devolve um décimo da diferença por mês, como já fazia com os servidores | sim: em 1926 o mundo tem 6,3 milhões de soldados trabalhando, contra 8,0 milhões pela regra antiga de 1 % da população |
| Tamanho em paz | muda devagar, por lei e por orçamento; o exército colonial (KNIL, exército da Índia) ficou de tamanho quase igual nas décadas de 1920 e 1930, fixado pela metrópole | cada janeiro, os homens em serviço em terra **na metrópole** seguem a parcela de 1925 sobre os homens em idade de serviço da metrópole, vezes a razão do efeito da lei de conscrição sobre o de 1925 (decisão 2); as formações coloniais ficam fora da regra e mantêm o tamanho; trocável em `peace.ron` | sim, devagar: a população cresce, o exército da metrópole acompanha |
| Treino | por coorte de recrutas; o treino se acumula durante o serviço | sobe 1/semanas-de-treino do tipo por semana até o completo; recruta novo entra sem treino e dilui a média da formação | só no combate (fatia C); a tela mostra o estoque |
| Mobilização | a reserva se apresenta em dias ou semanas, por classe, e sai do trabalho | comando (`Mobilize`, decisão de Agenda com dois passos): a cada semana se apresenta um quarto do que resta, no mínimo mil homens; os reservistas chegam com 70 % de treino e sem equipamento, que é comprado aos poucos. Desmobilizar devolve todos de uma vez | sim: tira homens do trabalho enquanto dura |
| Reposição de equipamento | gradual, pela produção e pelo orçamento | a falta de cada formação é comprada em 26 semanas (`replace_weeks`) | sim: é demanda à indústria bélica |
| Reserva de guerra | estoque em depósito (fuzis, munição, peças) do qual a mobilização tira o equipamento dos reservistas | o que sobra do teto vai ao depósito; quem falta equipamento saca dele primeiro | sim: a mobilização equipa os reservistas em semanas, não em meses |
| Troca de geração | unidade a unidade, ao longo de uma década ou mais, quando a indústria (ou o fornecedor estrangeiro) entrega | uma parcela do efetivo por semana, em `modernize_years` anos, enquanto a sobra do teto paga; a aba mostra cada geração em sua linha | sim: o fogo vem do equipamento |
| Desgaste | contínuo | 2 por mil do valor por semana, cerca de um décimo por ano | sim: é o que a compra repõe |

**Compras do Estado.** As cinco linhas militares da cesta do Estado (40 % dos bens) dão lugar ao
pedido das formações, e o teto do orçamento militar fica o de antes: a parte da cesta que era
militar, sobre o orçamento de bens que a lei dá. A parte civil (60 %) recebe o mesmo dinheiro de
antes. Dentro do teto, em ordem:
1. **Necessidade:** o consumo do catálogo vezes `upkeep_scale`, mais a reposição do que falta a
   cada formação (em `replace_weeks`). Passando do teto, tudo é cortado igual.
2. **Modernização:** com sobra, uma parcela de cada formação passa por semana à geração seguinte
   do tipo, em `modernize_years` anos para o efetivo inteiro (10, valor de desenho). Isso só vale
   quando o país faz a tecnologia da geração (estágio industrial) ou ela já se difundiu em algum
   lugar e pode ser comprada fora. Os homens que passam levam o equipamento e o treino. O que falta
   da geração nova entra como reposição nas semanas seguintes, e a passagem para quando a sobra não
   paga essa reposição.
3. **Reserva de guerra:** o que ainda sobra compra bens militares na proporção da cesta militar
   de antes (armas leves, munição, artilharia, navios, aviões) e vai para o depósito do país.
   As formações a que falta equipamento sacam dele antes de qualquer compra: os reservistas
   chamados, a parte do efetivo que passou à geração nova e o desgaste da semana. O depósito se
   gasta como o resto (2 por mil por semana) e aparece na aba Forças. As formações ficam no máximo
   com a dotação; antes do depósito, a infantaria britânica chegava a 12 vezes a dotação em um ano.

   **Por que na proporção da cesta, e não do equipamento das formações.** A indústria bélica de
   1925 está dimensionada para a cesta. Pelo valor do equipamento, a sobra iria quase toda para
   navios, porque as frotas valem mais que os exércitos, e pediria aos estaleiros o dobro do que
   fazem. Só 44 % do pedido de navios seria comprado, e o resto do dinheiro ficaria parado: na
   primeira rodada assim, os bens militares ficaram 26 % abaixo da `main`, e a dívida das grandes
   economias saiu da faixa.

O teto inteiro é gasto, como antes das forças: a demanda à indústria bélica e o orçamento ficam no
nível da `main`, agora com o que as forças de fato usam.

Dois acertos de unidade e de calibração:
- **Dólares de 1925.** O catálogo conta o equipamento em lotes de dólares de 1925, e a economia
  dá preço em dólares de 2011. As quantidades dos bens vendidos por lote são multiplicadas na carga
  pelo fator do CPI-U (12,85, o mesmo que `economy.pt-BR.md` usa para o automóvel); o peso e o fogo
  por lote são divididos pelo mesmo fator, então o combate e a logística não mudam.
- **`upkeep_scale` = 1.** Multiplica só o consumo em paz (munição de treino, combustível,
  peças), não o desgaste do equipamento, e fica no catálogo como escrito. O consumo de 1926 é cerca
  de 0,4 % do PIB do mundo, e o resto do teto vai para equipamento. Uma escala maior só trocaria
  equipamento por munição de treino, que a indústria de 1925 não faz em quantidade bastante.

**Rodada de 101 anos sem guerra** (`90fba4f`, sem guerra, contra a mesma partida com a chave
neutra). Os bens militares do mundo ficam no nível de antes em 1935 e 1975 (+0,5 % e +1,7 %), e
11,6 % acima em 2024. O PIB mundial fica dentro da faixa de reembaralhamento em 1935 e 2024 e sai
dela em 1975 (+3,2 %, contra 2σ de 2,5 %). A dívida de 5 a 6 das dez maiores economias sai da
faixa a cada data, nos dois sentidos, como já saía antes do depósito. A faixa por país tem só três
amostras, então é estreita demais para julgar um país sozinho. O nível alto de 1975 em diante é o
da cesta do Estado, não destas forças. Na vida real o gasto militar em paz das potências fica de
2 a 5 % do PIB, pago e equipamento juntos; recalibrar o teto é do equilíbrio fino, depois da
fase 6.

**Dependência anotada: o tamanho do orçamento militar.** O teto é a parte militar da cesta do
Estado, uma parcela fixa do orçamento de bens, e por isso cresce com o Estado ao longo do século
(7,5 % do PIB mundial em bens militares em 2024). Na vida real, o gasto militar em paz acompanha a
ameaça percebida e a lei de cada país: subiu na corrida armamentista dos anos 1930 e na Guerra
Fria e caiu depois de 1991. A ameaça percebida é da IA estratégica (fase 6), e a lei é o orçamento
de cada país (`politics`). Até lá o teto fica o herdado, sem calibrar. A série real para o placar
é a do SIPRI, via Banco Mundial (`MS.MIL.XPND.GD.ZS`, de 1960). Ela está em `fetch.py --only
military`, só local, porque os termos do SIPRI ainda não foram lidos (`data/history/SOURCES.md`,
"Left out").

**Por que o exército colonial fica fora da regra de janeiro.** Escalado pelos homens da
metrópole, o exército colonial crescia com a população da metrópole e tirava gente das colônias.
Com as forças ligadas, isso levou a Holanda a −64 % e a Índia britânica a −48 % do PIB em 2024,
contra a faixa de oito amostras da `main` (b2acc61). Com o exército colonial fixo, as duas ficam
em −1 % e −3 %, e o PIB mundial volta à faixa (+1,6 %, 2σ ±2,2 %). Experimentos E1 a E4 do PR de
ligar as forças.

**Chave: as forças ligadas.** As forças entraram desligadas (decisão de 2026-11-17: regra que
muda o hash de todos os países entra desligada) e foram ligadas por um PR próprio, julgado pelos
agregados contra a faixa de oito amostras da `main` (`03b00cb`, `tools/bench/band.sh`). A chave é
`forces` em `data/rules.ron`, agora `true` (`Switches::SHIPPED_ON`); desligada, os soldados seguem
a regra antiga do `peace.ron` (`soldiers: PopulationShare(10)`).

Rodada de 101 anos com as forças ligadas contra a faixa (base mais oito empurrões):

| Ano | PIB mundial | 2σ | População mundial | 2σ |
|---|---|---|---|---|
| 1935 | +0,78 % | ±0,83 | −0,01 % | ±0,01 |
| 1975 | −0,36 % | ±3,99 | −0,01 % | ±0,19 |
| 2015 | +2,32 % | ±3,74 | −0,39 % | ±0,66 |
| 2024 | +3,14 % | ±3,86 | −0,51 % | ±0,74 |

- **Dentro da faixa** em todas as décadas, no PIB e na população do mundo. Das doze maiores
  economias, só o Japão de 2024 sai (+6,3 % contra ±3,8).
- **Por território:** em 1925 metade sai, porque a faixa quase não abre no começo e as forças
  trocam os soldados dos pops no primeiro dia; de 1945 em diante, cerca de 9 % dos territórios
  saem a 2σ, contra 5 % por acaso.
- **O que muda de propósito:** os soldados são os homens das formações. São 6,4 milhões em 1926 e
  13 milhões em 2024, contra 8,0 e 35 milhões da regra antiga (1 % da população); a ordem de
  grandeza mundial real é de cerca de 20 milhões em armas.
- **Dependência anotada:** os bens militares ficam acima da regra antiga em 2024 (9,3 % contra
  8,2 % do PIB): o teto inteiro é gasto e o depósito compra na proporção da cesta. Os dois níveis
  vêm da cesta do Estado, alta demais diante dos 2 a 5 % reais; recalibrar o teto é da alavanca
  D3 e do equilíbrio fino, depois da fase 6.
- **O PIB a mais de 1975** que a faixa de três amostras acusava some com a faixa de oito (−0,4 %
  contra ±4,0). A queda do fim do século (Holanda, Índia britânica) vinha do exército colonial
  escalado pelos homens da metrópole, corrigido no #195.

### O exército de paz pela turma (1a, chave `peace_army_by_class`, desligada)

**O defeito medido** (`docs/calibration-war.pt-BR.md`; rodada de 2026-12-05, perfil cheio + I1 +
`construction_loop_fix`):
- Com `law_scaling`, o alvo de paz de cada janeiro é a parcela de 1925 dos homens em idade, vezes o
  efeito `conscription` da lei em vigor sobre o da lei de 1925.
- O exército voluntário vale 20, o serviço seletivo 300 e o universal 800. Quem sai do voluntário
  multiplica o exército por 15 ou por 40, de uma vez.
- O `ai_mobilise` troca a lei em 1926. No janeiro seguinte:
  - a Irlanda vai de 17 000 a 256 293 homens (fator 15,08);
  - a Pérsia, o México e o Iraque também ficam perto de ×15.
- Com o universal, a Irlanda chega a 29 % do povo sob armas em 1940.
- Esse exército pesa na crise: em 1937 o Reino Unido cede a Irlanda do Norte à Irlanda, que a
  exigiu (W3).

**A regra (o processo real, por turma):**
- Os recrutas sob armas são a turma do ano vezes a parte que a lei chama, vezes os meses de
  serviço sobre 12.
  - A turma é a dos homens em idade de serviço sobre os seus 27 anos.
  - A parte que a lei chama é o efeito `conscription`, por mil.
- O exército de 1925 já contém os recrutas da lei de 1925. Uma lei nova soma ou tira a diferença,
  `turma × (lei × meses − lei de 1925 × meses de 1925) / 12 000`.
- O exército anda até esse alvo no máximo uma turma por ano (a turma que a lei mais forte chama),
  como as classes que entram e saem.
- Os meses vêm da reserva por coorte quando ela está ligada (o serviço do país, ou o que o
  jogador e a IA fixam). Sem ela, vêm de `by_class.law_months`: voluntário 0, seletivo 12,
  universal 24. São valores de desenho, os mesmos da reserva.

**Na Irlanda de 1927:**
- turma de 22 600; o seletivo soma 30 % dela por 12 meses;
- 17 000 → 23 780, e não 256 293;
- com o universal de 1935, o alvo é 53 160 (1,7 % do povo), alcançado em dois janeiros.

**A rodada** (`main` `6bf982b0`, data hash `a579301e605ba340`; perfil cheio + I1 +
`construction_loop_fix`; 101 anos, 2 threads, Nice 19). A tabela mostra os maiores em soldados
sobre a população (metrópole e colônias), em %:

| Ano | Desligada | Ligada |
|---|---|---|
| 1930 | IRL 8,4 · MEX 7,4 · PRS 5,6 · IRQ 2,2 · EST 2,0 | EST 2,0 · NZL 1,3 · FIN 1,3 · ALB 1,3 · LAT 1,3 |
| 1940 | IRL 28,7 · PRS 14,9 · MEX 7,4 · IRQ 4,9 · ALB 3,4 | EST 2,2 · FIN 1,8 · IRL 1,7 · ALB 1,7 · MEX 1,6 |
| 1960 | IRL 28,3 · PRS 14,7 · MEX 7,3 · IRQ 5,8 · ALB 3,1 | EST 2,1 · ALB 1,7 · FIN 1,6 · IRL 1,6 · MEX 1,5 |
| 1990 | IRL 26,9 · PRS 15,5 · MEX 8,0 · IRQ 6,0 · ALB 3,1 | EST 1,8 · MEX 1,8 · ALB 1,6 · IRL 1,5 · PRS 1,4 |
| 2025 | IRL 24,3 · PRS 14,8 · MEX 7,8 · IRQ 6,1 · ALB 3,1 | EST 1,9 · PRS 1,6 · MEX 1,6 · ALB 1,6 · FIN 1,5 |

- O mundo fica com 0,34 % do povo sob armas em 1938 (0,51 % desligada) e 0,28 % em 2025 (0,40 %).
- A Irlanda do Norte fica com o Reino Unido. A crise IRL→GBR de 1937 nem abre: a cessão vinha do
  exército inflado.
- Guerras: 15 contra 20. Crises: 22 contra 23.
- PIB mundial em 2025: 1,06e14 contra 1,01e14.
- Hash final ligada: `f14ce890…`; desligada: `5aa148ec…`, a mesma do `main` `00492133`.
- A hash padrão de 10 anos fica igual à do `main`.
- A lista dos 10 maiores por década está no PR.

#### A reposição pela turma (3b, chave `peace_refill_by_class`, desligada)

**O defeito medido** (rodada de 2026-12-05, perfil cheio + I1 + `construction_loop_fix` + 1a +
2a; log do tamanho de paz da China):
- A guerra contra a CSR leva o exército chinês de 8,97 para 4,97 milhões (janeiro de 1998).
- No janeiro seguinte a 1a o devolve a 9,15 milhões, porque o passo dela, de uma turma × lei
  (10,4 milhões × 0,4 = 4,17 milhões), limita só a variação líquida.
- A turma que termina o serviço também precisa ser reposta, e a entrada de fato passa da parte
  que a lei chama.
- Em 2002 acontece o mesmo: de 5,58 para 9,99 milhões.

**A regra:** com a chave (e a 1a), os homens que um janeiro traz ficam limitados à parte da turma
que a lei chama (`turma × lei / 1000`). Eles cobrem primeiro a turma que sai e depois o
crescimento.
- Os recrutas são a parte do exército que a lei mantém (`turma × lei × meses / 12 000` sobre o
  alvo, no máximo tudo) e saem uma turma a cada `meses / 12` anos.
- Em paz estável o alvo é o da 1a.
- Com a população crescendo e serviço de mais de 12 meses, o exército fica um pouco atrás do alvo:
  ele é a soma das turmas dos anos anteriores, que são menores.
- Depois de uma guerra, as baixas voltam ao longo de vários anos.

**A rodada** (2026-12-05, 101 anos, perfil cheio + I1 + `construction_loop_fix` + 1a + 2a, data hash
`3d62bdd2c7294c77`; hash final sem a 3b `36592015…`, com `ba52fbb3…`). Soldados da China no fim
do ano (a série `soldiers` do histórico: a pop de soldados em 1º de janeiro do ano seguinte), em
milhões:

| Ano | sem 3b | com 3b |
|---|---|---|
| 1997 | 14,01 | 7,82 |
| 1998 | 10,52 | 8,31 |
| 1999 | 11,03 | 9,08 |
| 2000 | 10,60 | 15,57 |
| 2001 | 16,70 | 9,70 |
| 2002 | 11,88 | 9,06 |
| 2003 | 11,34 | 9,50 |

- O pico de 2000 com a 3b não é entrada de janeiro (traço mensal da mesma rodada, hash final
  `ba52fbb3…`): a guerra CHN × CSR de 11 de janeiro a 7 de março mobiliza a reserva; na
  desmobilização, em 1º de abril, os soldados do exército marcam 126,7 milhões numa semana, a pop
  de soldados sobe a 28,9 milhões em maio e cai uns 8 % ao mês até 15,6 milhões no fim do ano,
  com o exército em 5,2 milhões. A entrada de janeiro de 2001 leva o exército de 5,22 a 7,26
  milhões.
- O exército da tabela é a pop de soldados; ela segue o exército com atraso depois de uma
  desmobilização.
- Em 2025 a China fica com 6,68 milhões sem a 3b e 6,69 com ela.
- Hash padrão de 10 anos com a chave desligada: `71d55cda…`, igual ao main.

## Reserva por coorte (item 9, atrás de `reserve_cohorts`, desligada)

Desenho do orquestrador (2026-11-23), com save 46. Código em `war/reserve.rs` e no passo 3 e 4 do
sistema `forces`; regra em `data/military/peace.ron`, `reserve_cohorts`. Desligada, a reserva é a
de 1925, parada, como antes.

| Peça | Como é na vida real | No jogo | Muda a simulação? |
|---|---|---|---|
| A classe que sai do serviço | todo ano a classe que cumpriu o prazo vai à reserva com o treino que tem, e outra entra | cada janeiro, os homens em serviço em terra na metrópole sobre os meses de serviço, vezes 12, entram na reserva como a coorte do ano anterior, com o treino médio das formações | sim: a reserva cresce onde há conscrição |
| O treino do reservista | cai fora do serviço; os cursos de reciclagem das leis dos anos 1920 mostram a perda, não o tamanho (Tchecoslováquia: 14 semanas no total, Armaments Year-Book 1924, p. 346) | cada coorte perde `training_loss` = 50 por mil por ano. **Valor de desenho**, sem fonte | só na mobilização: o reservista chega com o treino da sua coorte, não com 70 % |
| Quanto tempo na reserva | pela lei de cada país: França 28 anos, Polônia e URSS até os 40 | `countries` com página no Year-Book; sem número, `reserve_years` = 15 (**valor de desenho**); a coorte mais velha sai em janeiro | sim |
| Quem a mobilização chama | as classes mais novas primeiro | a coorte mais nova primeiro, cada uma com o seu treino; a formação chamada fica com a média ponderada | sim, na guerra |
| Desmobilizar | os homens voltam à reserva | voltam como a coorte do ano anterior, com o treino que têm | sim |
| A reserva e a economia | o reservista trabalha até ser chamado | igual: a reserva é uma conta, não sai da força de trabalho; quem é chamado sai, como antes | não, até a mobilização |
| O prazo do serviço | pela lei; a França passou de 1 para 2 anos em 1935 | `service_months` por país: o de 1925 com página, ou pelo efeito da lei (`law_months`: voluntário 0, seletivo 12, universal 24, **valores de desenho**). O jogador muda por `SetServiceMonths`, de 6 a 36 meses; a IA não muda (fase 6) | sim: o exército de paz cresce pela razão dos meses sobre os de 1925 |
| Prazo maior, gradual | a classe que ia sair fica mais um ano; o exército cresce ao longo do prazo novo | os meses em efeito sobem 12 por ano até o novo prazo, e a parte da classe que fica não vai à reserva naquele janeiro; encurtar vale no janeiro seguinte | sim |

**A reserva de 1925.** A reserva de `forces.ron` (onde há linha `reserve: true`) se divide em
coortes iguais pelos anos de reserva do país, a mais nova de 1924, o treino de cada uma caindo pela
perda por ano. A soma é a mesma (teste `the_reserve_is_the_sum_of_its_cohorts`). **Dependência:**
a maioria dos países de conscrição (França, Itália, Polônia, URSS, Japão) não tem linha de reserva
em 1925 e começa com a reserva vazia, que se enche classe a classe; o dado é da rodada de
calibração (o Year-Book dá as classes, não o total treinado).

**Conservação.** O que entra (a classe, a desmobilização) menos o que sai (a idade, a chamada) é a
variação da reserva, país a país (`men_in_and_out_balance`); a reserva do país é a soma das
coortes toda semana.

**O comando do jogador.** `SetServiceMonths { tag, months }`: o sistema o mantém entre 6 e 36.
A tela (Agendas, "Forças armadas em paz", "Prolongar o serviço…") vem do thread da interface no
mesmo trem, em dois passos e com ponto de restauração, e diz antes de confirmar quanto o exército
de paz cresce, em quantos anos (12 meses por ano) e quanto custa por ano. Até ela entrar, o comando
fica na lista de exceções de `player_commands`.

**Conferência de 1939 (medida, não meta).**
- França: 4.564.000 mobilizados em setembro de 1939 (Souvenir Français, *Les 100 de 1939*,
  pp. 2–3).
- Alemanha: cerca de 4,5 milhões (Vogel e Lieb, "Die Wehrmacht: Struktur, Entwicklung, Einsatz",
  bpb; **artigo sem página**).
- Classes alemãs de 1935: Reserve I e II abaixo dos 35 anos, Landwehr de 35 a 45 (TM-E 30-451,
  cap. I, seção VI, §2d: o manual americano, não a lei).

**Medido com a chave ligada** (`war_reserve::france_by_cohort_1925_to_1939`, fevereiro de cada ano,
sem a IA mudar o prazo):

| | 1925 | 1935 | 1939 |
|---|---|---|---|
| França, reserva (coortes) | 0 (0) | 4.453.198 (10) | 6.348.228 (14) |
| França, em terra na metrópole | 637.399 | 696.422 | 718.975 |
| França, mobilizável | 637.399 | 5.149.620 | 7.067.203 |
| Itália, mobilizável | 248.000 | 2.074.850 | 2.885.033 |
| Polônia, mobilizável | 276.375 | 1.860.822 | 2.590.636 |
| URSS, mobilizável | 530.000 | 3.561.674 | 4.972.114 |
| Alemanha, mobilizável | 100.000 | 96.843 | 94.539 |

França por coorte em 1939: de 479.316 homens (classe de 1938, treino 0,992) a 424.932 (classe de
1925, treino 0,514), cerca de 3,3 % a menos de treino por ano a mais fora.

**O que a medida mostra (para a calibração, não para corrigir aqui):**
- **A França passa da conferência:** 7,07 milhões mobilizáveis contra 4,56 milhões mobilizados em
  1939. A classe do jogo é todo o exército de terra sobre o prazo (465 mil por ano), e o exército
  de 1925 tem oficiais e engajados que não saem a cada 18 meses; a classe francesa real era da
  ordem da metade. Medida, não meta: entra no roteiro de calibração como a parcela de conscritos do
  exército de paz (dado com página a buscar).
- **A Alemanha fica em 95 mil:** a conscrição de 1935 é decisão de governo, e a IA não muda a lei
  nem o prazo (fase 6). Contra os 4,5 milhões de 1939, é dependência da IA, não erro da reserva.
- **A reserva de 1925 vazia** nos países de conscrição (dependência acima) faz 1925 subcontar.

**Neutralidade.** Desligada: o hash de 10 anos é o da main
(`71d55cda4ad2617e73f39398eeae582a5743f3a90ab85188ab7372f78657737b`) e a série de 101 anos é
idêntica à da main `ca718bf`. Ligada: o hash muda (a reserva entra no estado), e a série de 101 anos
continua idêntica à da main: em paz a reserva é uma conta e não tira ninguém do trabalho; só a
mobilização e o comando do jogador mexem na economia. CPU igual (442 s contra 438 s, ruído).

### Níveis de mobilização (chave `mobilization_levels`, desligada)

Código em `war/levels.rs`, lido pelo sistema `forces`, pelo orçamento militar da IA
(`war/budget.rs`) e pelo apoio à guerra (`war/support.rs`). Regra em `data/military/peace.ron`,
`mobilization`. Save 109 (`GameWorld::mobilization`). Comando `SetMobilization { tag, level }`.

**O defeito.** Toda guerra chamava a reserva inteira e podia gastar metade do PIB. Uma expedição
colonial mobilizava a metrópole como se fosse 1939.

| Nível | Reserva chamada | Teto do gasto de guerra |
|---|---|---|
| 0, exército em serviço | nenhuma | o orçamento de paz |
| 1, parcial | 10 % | 15 % do PIB |
| 2, ampla | 40 % | 25 % do PIB |
| 3, geral | toda | 50 % do PIB, como sem a chave |

São valores de desenho. Referências: a França chamou cerca de 200 mil reservistas para a Argélia
(1954–62), menos de 4 % da reserva que o jogo lhe dá, e 4,6 milhões de homens em setembro de 1939.

**A regra:**
- **Quem entra em guerra ou crise abre no menor nível que serve**, o jogador também. Serve o nível
  em que o lado tem 2 vezes o poder do inimigo, contando a reserva que o nível chamaria, já
  treinada no padrão do exército, e o equipamento do depósito. O que se compra depois não entra.
  - Metrópole invadida ou inimigo grande potência: nível 3.
  - Crise ainda sem guerra: no máximo 2.
  - Guerra colonial: o menor nível em que a expedição cabe no exército, no máximo 2. A guerra
    civil não tem esse teto.
- **Os países sem jogador reveem o nível no começo do mês.** Sobem um nível por mês (direto ao 3 se
  invadidos) e descem um depois de seis meses seguidos em que um nível menor serviria. O jogador
  muda o seu quando quiser.
- **A chamada para na parcela do nível.** Quem desce manda o excesso para casa, em parcelas com a
  `demob_follows_war` e de uma vez sem ela. Uma diferença de até um décimo não move ninguém.
- **O gasto de guerra vai até o teto do nível e nunca fica abaixo do de paz.**
- **O exército de paz só para a partir do nível 2:** turma do ano, tamanho de paz, modernização e
  encomendas de navios e aviões. Nos níveis 0 e 1 seguem como em paz.
- **Guerra colonial cansa mais com mais gente chamada:** a parcela da reserva em armas soma ao
  empenho que pesa a duração, até o peso inteiro.
- **`Mobilize`, o comando antigo,** é o nível 3 ou o 0. Um save jogado antes dos níveis abre no
  menor nível que cobre quem já foi chamado.

**Para a tela e a pasta da Fazenda:** `world.mobilization.of(país)` dá o nível, ou nada se o país
está em paz e sem mobilizar. Com a chave ligada, uma guerra em nível 0 não abre o teto de guerra
da Fazenda delegada; do nível 1 em diante, abre.

### A desmobilização em parcelas (D1, chave `demob_follows_war`, desligada)

Código em `war/demob.rs`, no passo 3 do sistema `forces` e em `econ::monthly::labour_region`.
Regra em `data/military/peace.ron`, `demob`. Save 81 (`GameWorld::war_demob`).

**O defeito medido** (2026-12-05, perfil cheio + I1 + `construction_loop_fix` + 1a + 2a + 3b, traço
mensal da China; `bf-study-data/war-cal/china/b3t`):
- Os soldados da economia (`war.soldiers`) eram recalculados só na primeira semana de cada mês.
  Em 6/03/2000 pegaram o pico da chamada da guerra China × Tchecoslováquia (126,7 milhões).
- A guerra acabou em 7/03, e os convocados voltaram à reserva na semana seguinte, todos de uma
  vez. O alvo, porém, ficou em 126,7 milhões até a primeira semana de abril.
- A pop de soldados anda 10 % da distância ao alvo por mês, nos dois sentidos. Na guerra ficou
  atrás: 4,5 milhões com 93 milhões no exército, e a mobilização quase não tirava gente do
  trabalho. Depois perseguiu o pico velho até 28,9 milhões e voltou devagar: 15,6 milhões no fim
  do ano, com o exército em 5,2.

**A regra:**
- Os reservistas voltam em parcelas mensais iguais ao longo de `demob.months`.
  - A parcela é fixada na primeira semana fora da guerra: os convocados divididos pelos meses,
    arredondados para cima.
  - A primeira volta na primeira semana do mês seguinte.
  - Cada parcela sai de todas as formações convocadas na proporção e entra na reserva (e nas
    coortes, com a reserva por coorte).
- Uma nova mobilização no meio da volta para as parcelas.
- Os soldados da economia são recalculados também em toda semana em que um país tem convocados
  (antes ou depois do passo da semana). Assim eles seguem a chamada e cada parcela.
- A pop de soldados fecha a distância inteira no mês. O reservista sai do ofício no mês da
  chamada e volta a ele quando a sua parcela chega. Isso vale também para o exército de paz: a
  turma de janeiro se apresenta no mês, e o passo anual da 1a e da 3b já é o gradual.

**Valor de desenho (fila de calibração):** `months: 3`. Os reservistas de uma guerra curta
voltaram em semanas. Os exércitos de 1945 levaram cerca de um ano (Estados Unidos e Reino Unido,
1945-46). Um prazo que dependa do tamanho da chamada ou da duração da guerra fica para a
calibração.

**O teste** (`tests/demob_follows_war.rs`): a Suíça, com 500 000 milicianos na reserva em 1925, é
mobilizada de janeiro a 1º de março de 1925.

| Data | Convocados sem | Convocados com | Pop de soldados sem | Pop de soldados com |
|---|---|---|---|---|
| 1º/03 | 449 942 | 449 942 | 14 903 | 344 313 |
| 10/03 | 0 | 449 942 | 51 785 | 452 342 |
| 10/04 | 0 | 299 961 | 46 862 | 452 342 |
| 10/05 | 0 | 149 980 | 42 430 | 302 361 |
| 10/06 | 0 | 0 | 38 439 | 2 400 |
| 20/07 | 0 | 0 | 34 856 | 2 400 |

Sem a chave, a pop de soldados ficou em 15 mil com 450 mil convocados. Depois da volta, ficou
acima do exército de paz (2 400) por meses.

**A China de 2000** (77 anos, perfil cheio + I1 + `construction_loop_fix` + 1a + 2a + 3b, sem e com
a D1, traço mensal; hash final sem `da952614…`, com `94bdb62f…`; data hash `72be6a9db953db5b`).
Guerra China × Tchecoslováquia de 11/01 a 7/03/2000. Milhões, no dia 1º:

| Mês | Exército sem | Pop sem | Exército com | Pop com |
|---|---|---|---|---|
| jan/2000 | 9,31 | 9,08 | 9,33 | 9,34 |
| fev | 5,02 | 4,74 | 80,52 | 5,11 |
| mar | 93,38 | 4,53 | 115,73 | 80,43 |
| abr | 126,66 | 18,03 | 118,78 | 123,84 |
| mai | 5,22 | 28,93 | 80,91 | 118,94 |
| jun | 5,22 | 26,60 | 43,04 | 43,09 |
| jul | 5,22 | 24,49 | 5,17 | 43,09 |
| jan/2001 | 5,22 | 15,57 | 5,17 | 5,18 |

- Com a chave, a chamada tira os homens do trabalho no mês: em março, 80 milhões na pop de
  soldados contra 4,5 milhões sem a chave.
- A volta leva as três parcelas de abril a junho. A pop fica um mês atrás do exército, porque o
  trabalho do mês roda antes da semana da parcela (a pop de 1º/06 é o exército de maio).
- No fim de 2000 a pop está no exército de paz (5,18 milhões), não em 15,57.

### A convocação de todos os ofícios (chave `call_up_from_all`, desligada; save 82)

Ligada no perfil rd1 desde 2026-12-22, com a `essential_men`.

**O defeito.** No rd1 a França convocou 16,5 milhões de homens em 1975, com 11,7 milhões de homens
de 18 a 45 anos na metrópole, e só 9,5 milhões entraram no grupo dos soldados: os outros lutaram sem
sair do trabalho nem receber soldo. São três causas: a turma que entra na reserva era homens em armas
× 12 ÷ meses de serviço, com o quadro permanente contado como se desse baixa todo ano; os soldados
saíam de um ofício só (camponeses ou, se não bastam, operários); e na dispensa todos viravam
camponeses (de 52,2 para 67,5 milhões de pessoas no mercado francês, de abril a julho de 1975).

**A regra.**

- **A turma limita a reserva.** Em janeiro entram na reserva, no máximo, os homens de idade ÷ 27 × lei
  de conscrição. O resto do exército é quadro, que fica. A reserva que já existe não é cortada: ela
  envelhece e sai pelos anos da lei, então o efeito chega turma a turma.
- **Ninguém luta sem existir.** A convocação para nos homens de idade da metrópole (ou nos
  trabalhadores dela, se forem menos), menos os que já estão de farda. Quem não cabe continua na
  reserva. O limite pela idade é mais apertado que o dos trabalhadores e segura também a reserva
  herdada de antes da chave.
- **As tropas coloniais ficam à parte, contadas uma vez.** As formações coloniais ficam nas colônias, e
  os homens delas saem dos ofícios das próprias colônias; por isso não entram no limite da metrópole nem
  na turma da reserva. Todo convocado é formação da metrópole. O país que perde a última colônia passa
  a ter as formações coloniais restantes na metrópole, e elas contam no limite a partir daí.
- **De todos os ofícios.** O estado cede soldados de cada ofício na proporção do tamanho dele. Isenção
  por ofício (mineiro, operário de guerra) é decisão de lei e fica para depois.
- **De volta ao ofício que deixou** (`econ::called`): o jogo guarda, por estado, quantos saíram de
  cada ofício. Cada parcela de dispensa volta na proporção do que está guardado, e os mortos saem do
  registro na mesma proporção. O posto do servidor e do clérigo fica guardado.
- **Quem não acha mais o emprego** entra como desempregado do próprio ofício. A partir daí vale a
  regra comum do mês: um décimo dos parados por mês vai ao ofício vizinho (o qualificado vira
  operário; o operário volta à terra se a cidade não paga melhor ou não tem lugar).
- **Os soldados do começo do jogo** (e de um save anterior ao 82) não têm ofício anotado: na baixa
  eles se espalham pelos ofícios do estado, pelo tamanho de cada um.
- O grupo dos soldados fecha a diferença inteira no mês, com ou sem `demob_follows_war`.
- A poupança segue a pessoa na ida e na volta com `savings_follow_people` (PS1, `state.pt-BR.md`).

**Limites conhecidos:**

- O grupo dos soldados anda no dia 1 e a convocação anda toda semana; dentro do mês os dois números
  diferem.
- Nada reserva homens para a economia sem a chave `essential_men` (CV1, abaixo). Na rodada rd1 de 101 anos com esta chave e a PS1, a França de
  março de 1985 chega ao limite: 12,5 milhões de farda, todos os homens de 18 a 45 anos da metrópole.

### O teto da convocação (CV1, chave `essential_men`, desligada)

Decisão do dono de 2026-12-22. Só age com `call_up_from_all` ligada. As duas estão ligadas no perfil
rd1 (`rules-together.pt-BR.md`).

**A regra** (`war::system::Forces::men_to_call`): a convocação para quando 600 ‰ dos homens de 18 a
45 anos da metrópole estão em uniforme, com o exército de paz na conta. Os outros 400 ‰
(`reserved_share` em `data/military/rules.ron`) ficam no trabalho: minas, ferrovias, fábricas de
armas, campo, e os inaptos.
- **Gradual:** o teto só para a chamada, semana a semana. Ninguém volta para casa por causa dele, e
  quem não foi chamado continua na reserva.
- Os 200 ‰ que estavam em `reserved_share` não tinham fonte e a convocação do jogo não os lia.

**De onde vem o número:** 600 ‰ é o primeiro número redondo que nenhum país lido passou. Conta só quem
estava em uniforme ao mesmo tempo; o acumulado de uma guerra inclui mortos e dispensados.
- Alemanha, 1º de setembro de 1943: 9.823.000 na Wehrmacht ([bpb, a partir do BA-MA RW 4/v.
  489](https://www.bpb.de/medien/205585/07_verpflegungsst%C3%A4rken.pdf)) sobre 16,8 a 17,4 milhões de
  homens de 18 a 44 (censo de 17 de maio de 1939, *Wirtschaft und Statistik* 1940, nº 23, p. 519): de
  56 a 59 %. O numerador inclui maiores de 45 e gente de fora do território de 1939.
- Canadá, maio de 1945: 42,4 % ([Stacey, *Arms, Men and Governments*, 1970, apêndice
  O](https://archive.org/download/31761117081471/31761117081471_djvu.txt)).
- URSS, Itália, Áustria-Hungria e França, que lutaram em casa, não foram achadas por faixa de idade.

**Limite conhecido:** a chamada tira de todos os ofícios por igual; reservar por ofício (mineiro,
ferroviário, agricultor) fica para depois.

**Medida** (2026-12-22, 101 anos, rd1 mais `peace_army_budget` e `call_up_from_all`, uma rodada de
cada; dados em `bf-study-data/war-cal/rd1/three`). "Três" é CV1, OB1b, MU1 e `depot_cap` juntas.

| França, metrópole | sem | CV1 | três |
|---|---|---|---|
| pico em uniforme (% dos homens de 18 a 45) | 100,0 (mar/1985) | 60,0 (mar/1985) | 60,0 (mar/1975) |
| pico (milhões) | 12,49 | 7,49 | 7,08 |
| convocados em 1965 / 1975 / 1985 (milhões) | 7,47 / 9,64 / 11,44 | 5,62 / 6,05 / 6,44 | 5,65 / 6,10 / 6,49 |
| meses acima de 45 % | 12 | 8 | 8 |

O segundo maior pico sem a chave é o da Bélgica em 1951, 45,1 %. Em paz a CV1 não muda nada do gasto
militar.

### O teto de orçamento e de equipamento (OB1, chaves `peace_army_budget` e `call_up_by_kit`, desligadas)

Decisão do dono de 2026-12-05 (OB1, "recomendadas em todas"): A + B; C, o soldo dos convocados
no teto de guerra do `ai_budget`, fica fora.

**O defeito medido** (no código): nada limitava o número de homens.
- O soldo sai do Tesouro pela folha (`econ::week`): salário × peso × `public_pay` × soldados ×
  `pay_share`. Sem crédito, é pago em atraso, mas ninguém é dispensado.
- O piso do orçamento militar da IA (`ai_budget`, `needs_of`) é o que as próprias forças
  consomem. Ele segue o exército, não o limita.
- A reserva (as turmas que serviram, 15 anos) é chamada a uma fração por semana, sem olhar
  dinheiro nem arma. Na rodada rd1, a França convocou 20,5 milhões contra a Argélia em 1985; no
  perfil cheio, a China convocou de 115 a 124 milhões em 2000.

**A, o exército de paz cabe no orçamento** (`peace_army_budget`, `war::system::budget_target`):
- Em janeiro, o alvo do exército de terra é no máximo os homens cujo soldo e manutenção cabem em
  `budget.land_mille` por mil do PIB do ano anterior, por semana.
- O custo de um homem é a média do exército como ele está: a manutenção do catálogo aos preços da
  semana (comida e roupa incluídas) mais o soldo. O voluntário e o quadro ganham o salário médio do
  Estado (a folha da última semana sobre os servidores). O conscrito ganha
  `budget.conscript_pay_mille` desse salário.
  - São conscritos os homens que a lei tira de cada turma × os meses de serviço, até o tamanho do
    exército. O resto é voluntário ou quadro.
  - **24 ‰, com fonte para a Polônia:** o soldado raso de 1938–39 recebia até 5 zł por mês, e um
    professor primário ou funcionário de baixo escalão, 210 zł ([Portal Obronny, "Jak się wiodło
    zawodowym żołnierzom w II
    Rzeczypospolitej"](https://portalobronny.se.pl/historia/jak-sie-wiodlo-zawodowym-zolnierzom-w-ii-rzeczypospolitej-aa-hQa8-GhFW-j2HZ.html)).
    O texto diz que as cifras são máximas. Para os outros países e épocas é valor de desenho.
- **Gradual: quem serve completa o tempo.** O corte só diminui a turma que entra. Em cada janeiro o
  exército perde no máximo `budget.cut_mille` (250 ‰, valor de desenho, sem fonte) dos homens cujo
  tempo acaba no ano.
  - O tempo do conscrito é o da lei. O do voluntário é `budget.volunteer_months`: 84 meses, os sete
    anos de serviço ativo da infantaria de linha britânica (Liga das Nações, *Armaments Year-Book*,
    15º ano, Reino Unido, "Reserve Forces"). Fora do Reino Unido é valor de desenho.
  - Um alvo que a lei já cortou mais fica como está.
- **Limite conhecido:** sem a chave `conscript_payroll` o soldo do conscrito vale só nesta conta. O
  Tesouro paga ao grupo dos soldados o salário de servidor (`econ::week`), então o gasto real do jogo
  com um exército de conscritos é maior que o que o teto enxerga. Com ela, os dois usam o mesmo
  número (OB1b, abaixo).

**Medida** (2026-12-22, 101 anos, perfil rd1 mais esta chave, uma rodada de cada; dados em
`bf-study-data/war-cal/rd1/ob1`). Feita sobre o main f0e0238b, sem a PS1. Exército de terra, manutenção e soldo, soma de 40 países, em
dezembro do ano anterior. "Sem a conta" é a mesma regra com o soldo de servidor para todos.

| ano | com a conta do conscrito: teto vê / Tesouro paga (‰ do PIB) | acima do teto / cortados | sem a conta: teto vê / Tesouro paga | acima / cortados |
|---|---|---|---|---|
| 1930 | 5,1 / 7,9 | 2 / 1 | 8,7 / 7,5 | 9 / 6 |
| 1950 | 3,9 / 6,8 | 1 / 1 | 7,4 / 6,4 | 8 / 3 |
| 1970 | 3,3 / 6,0 | 0 / 0 | 6,7 / 5,8 | 8 / 6 |
| 1990 | 2,9 / 5,9 | 0 / 0 | 6,8 / 5,8 | 5 / 5 |
| 2010 | 2,5 / 5,5 | 0 / 0 | 6,3 / 5,4 | 6 / 3 |

- Com a conta do conscrito o teto quase não corta: 27 países-ano em 101 anos, só 3 países. Em 1930
  a Estônia paga 39,7 ‰ e o teto vê 20,7 ‰.
- O maior corte de um ano é 12,5 % nas duas rodadas. A Romênia, que perdia de 50 a 61 % num ano
  antes do corte gradual, perde no máximo 12,5 % (sem a conta) ou não passa do teto (com ela).
- Pagar ao conscrito o que o teto conta (OB1b) não faz o teto cortar mais: a conta é a mesma. O que
  muda é a folha que o Tesouro paga.

**B, a convocação pelo equipamento** (`call_up_by_kit`, `war::system::kit_men`):
- A reserva só se apresenta até onde o depósito equipa a infantaria (o equipamento da geração
  0 por elemento). O equipamento vai com os homens, para a formação convocada.
- O resto espera o depósito encher, com as compras acima das necessidades e a conversão da
  indústria (EG1). Gradual pelo ritmo da indústria.

**Valor de desenho (fila de calibração):** `land_mille: 20`, 2 % do PIB.

**As amostras** (2026-12-05, protótipos em ramo descartável, 101 anos, perfil rd1 + 1a + 2a + 3 +
3b + D1; dados em `bf-study-data/war-cal/rd1/d1`):
- A em 20 ‰ prende a China no começo e deixa as outras grandes potências longe do teto; quem passa
  dele são exércitos menores. Com o soldo inteiro para todos (antes do soldo do conscrito), estavam
  acima do teto 13 países em 1927, 15 em 1935, 10 em 1955 e 7 em 1985. Na China, em 1927 o alvo era 1,66 milhão e o orçamento
  pagava 1,65. Depois o PIB chinês cresce mais que o exército: em 2025 a China fica com 6,88
  milhões, contra 6,90 sem A.
  - O mundo sob armas cai em 1939 e 1950 (0,31 % contra 0,34 % e 0,33 %).
- B prende quando o depósito é fino. A Bélgica de 1951 parou em 4 semanas, e 440 mil
  reservistas ficaram em casa.
  - A França de 1965 tinha no depósito 19,95 milhões de armas leves e 10,49 milhões de artilharia,
    o bastante para 15,5 milhões de homens na primeira semana. O depósito acumula sem teto a
    sobra semanal do orçamento acima das necessidades.
  - Assim a França ainda convoca 21,26 milhões em 1985. O teto do depósito é a D2, a seguir.

### O soldo do conscrito (OB1b, chave `conscript_payroll`)

Decisão do dono de 2026-12-22. Desligada no padrão do jogo, ligada no perfil rd1 junto com a `career_cadre`
(OQ1, abaixo). Não depende da `peace_army_budget`.

**O defeito.** O Tesouro paga a todo soldado o salário de servidor. Em 2010 (rd1) o teto da OB1 vê
2,5 ‰ do PIB em exército de terra e o Tesouro paga 5,5 ‰.

**A regra** (`war::conscript`):
- **Quem é conscrito:** os homens que a lei tira de cada turma × os meses de serviço, até o tamanho
  do exército, como na OB1. O resto é quadro ou voluntário e ganha o salário de servidor. A lei de
  exército voluntário não conta como conscrição.
- **Quanto ganha o conscrito:** uma parte do salário de servidor que cresce com o PIB por habitante
  do ano anterior, em dólares de 2011: 35 ‰ a 10 mil, 62 a 20 mil, 98 a 35 mil, com piso de 20 e teto
  de 130 (`conscript_pay` em `data/military/peace.ron`).
- **Quanto ganha o reservista convocado:** o mesmo soldo, mais 300 ‰ de auxílio à família.
- **O conscrito come do exército:** comida e roupa dele já são compradas pela manutenção das forças,
  então o grupo dos soldados tem essas necessidades atendidas na proporção dos conscritos.
- **Um número só:** o teto da `peace_army_budget` e a folha do Tesouro leem a mesma conta; ela
  substitui os 24 ‰ fixos.
- **Gradual:** uma lei nova muda a folha turma a turma. A conta usa a média das leis em vigor nos
  meses de serviço de quem está no quartel (`politics.changes`), sem campo novo no save. A renda anda
  devagar e é lida uma vez por ano.

**De onde vem a curva.** Vinte pontos de oito países, de 1938 a 2016; a renda explica 61 % da
variação e o ano sozinho, 30 %. Por isso não há calendário. O erro típico é de um terço para cima ou
para baixo. Os denominadores variam (salário mínimo, médio ou de professor), então os pontos servem
de ordem de grandeza. Alguns, em ‰ do salário de comparação:
- França: 33 em 1959, 44 em 1965, 26 em 1970 ([Sénat, relatório 96,
  1985–86](https://www.senat.fr/rap/1985-1986/i1985_1986_0096_03_45.pdf); [moção 53,
  1958–59](https://www.senat.fr/leg/1958-1959/i1958_1959_0053.pdf)) e 79 em 1999 ([Assemblée
  nationale](https://questions.assemblee-nationale.fr/dyn/11/questions/QANR5L11QE36507.pdf)).
- Polônia, 24 em 1938 (fonte acima, na OB1); Alemanha Ocidental, 87 em 1981 (Bundestag, Drs. 9/661,
  projeto de lei); Coreia do Sul, 86 em 2010 (Korea Times, 2011).

O auxílio de 300 ‰ é valor de desenho: no Reino Unido, em setembro de 1939, soldo e auxílio à esposa
somavam 31 xelins por semana contra 69 do salário médio masculino (450 ‰, Hansard), e nem todo
convocado é casado.

**Limites conhecidos:**
- O Reino Unido (de 2,4 a 5,2 vezes acima da curva), os EUA de 1970, Israel e o Brasil de 2015 ficam
  fora dela; ninguém tem exceção. A França também pulou de 54 para 174 ‰ de 1974 para 1975 por decisão
  política, que a curva não reproduz.
- O PIB por habitante é o do mercado inteiro, colônias incluídas: a metrópole de um império lê uma
  renda menor que a dela.
- No primeiro ano não há PIB do ano anterior e vale o piso.
- A folha entra no PIB ao custo, e o Estado compra bens na proporção dela (`GOODS_PER_PAYROLL`): uma
  folha menor derruba os dois sem ninguém ter produzido menos.

**Medida** (mesmas rodadas da CV1; todas com `peace_army_budget` e `call_up_from_all`). Soldo mais bens
militares, em % do PIB; entre parênteses, só o soldo.

| | sem | OB1b |
|---|---|---|
| mundo, 1930 | 1,97 (0,64) | 1,72 (0,33) |
| mundo, 1970 | 1,37 (0,48) | 1,16 (0,21) |
| mundo, 2022 | 1,32 (0,43) | 1,11 (0,19) |
| França, 1965 | 4,01 (2,40) | 2,58 (0,97) |
| França, 1985 | 5,83 (2,31) | 4,15 (0,86) |
| Bélgica, 1951 | 4,24 | 2,75 |
| Polônia, 1938 | 3,63 (1,62) | 2,20 (0,04) |

- **O PIB menor é em parte contabilidade.** Em 2022 o do mundo cai de 103,80 para 102,76 trilhões:
  0,27 é a folha menor, que entra ao custo, e 0,77 é produção, com queda **não provada**. É uma rodada por
  versão, e a produção varia entre os três valores de auxílio tanto quanto o próprio efeito (em 2010,
  84,77 com 300 ‰, 85,13 com 0, 85,04 com 450, contra 85,09 sem a chave). A parte de produção inclui os
  bens que o Estado deixa de comprar pelo `GOODS_PER_PAYROLL`, que não foram separados.
- **O auxílio à família só pesa em ano de guerra.** Com 0, 300 e 450 ‰, o soldo da França em 1985 é
  0,41, 0,86 e 1,14 % do PIB. O gasto do mundo e os picos de homens quase não mudam.
- **Falta um quadro mínimo.** Onde a lei convoca muito, a conta trata o exército inteiro como conscrito,
  sem oficiais nem sargentos de carreira. Em 1938, 6 dos 44 países com exército pagam menos de 5 % do
  soldo cheio (BRA, LTU, POL, ROM, SOV, YUG); em 1970, 8 de 45. O soldo desses países sai baixo demais.
  A `career_cadre` (QP1, abaixo) corrige.
- **O Brasil muda de lei com a OB1b e o `depot_cap` juntos.** O impulso da `ai_mobilise` em janeiro de
  1926 é 470 sem as chaves e com cada uma sozinha, e 510 com as duas; o limiar é 500. A IA adota o serviço
  universal e não volta atrás: 1,73 milhão de homens em 1990, contra 254 mil. É defeito do limiar, não do
  soldo: 36 de 82 países já estão acima dele naquele janeiro sem nenhuma das chaves.

### O quadro de carreira (QP1, chave `career_cadre`)

Complemento da OB1b; só age com `conscript_payroll`. Desligada no padrão do jogo, ligada no perfil rd1 pela
decisão do dono de 2026-12-22 (OQ1).

**O defeito.** Onde a lei convoca mais gente do que o exército comporta, a OB1b conta o exército inteiro
como conscrito, sem oficiais nem sargentos de carreira. O soldo médio cai a 2,7 % do cheio na Polônia de
1938 e a 3,5 % na URSS de 1970.

**A regra** (`war::conscript::ConscriptPayRule::conscripts`):
- Pelo menos `cadre_mille` do exército de terra em paz é de carreira e ganha o salário de servidor. Os
  conscritos são o menor entre os que a lei toma e o resto.
- Quem já tem mais profissionais que o piso não muda (França, Reino Unido).
- O reservista convocado, a marinha, a força aérea e a tropa colonial ficam fora da conta.
- A folha do Tesouro e o teto da `peace_army_budget` leem a mesma conta. Nada novo no save.

**O valor: 150 ‰, de desenho, dentro da faixa das fontes.** Oficiais e sargentos de carreira sobre o
efetivo:

| País | Ano | % | Fonte |
|---|---|---|---|
| Romênia | c. 1923 | 14,7 | [Armaments Year-Book 1924](https://deriv.nls.uk/dcn23/1939/6472/193964723.23.pdf), p. 669 |
| Tchecoslováquia | 1923 | 14,9 (parte provável) | idem, p. 347 |
| Itália | c. 1923 | 8,9 a 12,5 (não separa o sargento conscrito) | idem, p. 514–515 |
| Polônia | c. 1923 | até 20,8 (não separa) | idem, p. 645 |
| Romênia | 1938–39 | 17,7 (parte provável) | [Armaments Year-Book 1939/40](https://deriv.nls.uk/dcn23/1939/7130/193971305.23.pdf), p. 300 |
| Finlândia | 1936–39 | 19,9 | idem, p. 126 |
| Alemanha Ocidental | 1970 | 50 (com contratos por prazo) | [Weißbuch 1970](https://dserver.bundestag.de/btd/06/007/0600765.pdf) |

As fontes contam a categoria, não o salário: nenhuma prova que o sargento de carreira ganhava o salário
cheio. A URSS ficou sem número, porque a fonte não separa o reengajado do conscrito.

**Limite conhecido.** O quadro real se forma em anos. Aqui ele acompanha o exército no mesmo ano. Como o
exército já muda de janeiro a janeiro e a diferença só mexe no soldo, não há estoque de sargentos.

**Medida** (2026-12-22, rd1 de 92 chaves, uma rodada de 101 anos por versão). Soldo do mundo em ‰ do PIB, em
junho; a coluna "sem" vem das rodadas da OB1b, acima, com um perfil anterior:

| | sem | OB1b | OB1b + QP1 |
|---|---|---|---|
| 1930 | 6,53 | 3,36 | 3,67 |
| 1970 | 5,02 | 2,23 | 2,56 |
| 2022 | 4,83 | 2,04 | 2,33 |

| Soldo médio sobre o cheio | OB1b | OB1b + QP1 |
|---|---|---|
| Polônia, 1938 | 2,7 % | 17,3 % |
| Romênia, 1938 | 3,7 % | 18,2 % |
| URSS, 1970 | 3,5 % | 17,8 % |
| Turquia, 2016 | 5,2 % | 19,5 % |
| Japão, 1938 | 22,7 % | 34,2 % |
| França, 1938 | 47,4 % | 47,3 % |

- **O defeito some:** de 10 a 16 dos cerca de 45 países com exército pagavam menos de 15 % do soldo cheio;
  com o quadro, nenhum.
- **O Japão muda mais que o piso** porque a marinha dele já ganhava o cheio: o quadro soma-se a ela.
- **O mundo quase não muda.** PIB de 2022: 103,34 trilhões sem as duas, 102,99 com a OB1b, 103,49 com as
  duas (faixa de nove rodadas do rd1 de 90 chaves: 103,00 a 104,95). Soldados em 2022: 22,05, 21,88 e 21,93
  milhões (faixa: 22,03 a 22,20).
- **População de 2025:** 8.224, 8.226 e 8.204 milhões. A última fica 0,4 % abaixo da faixa (8.234 a 8.263);
  a rodada sem as chaves também está abaixo dela. Com uma rodada por versão, não dá para separar isso do ruído.

**Cinco pares** (2026-12-22, rd1, 101 anos, sem as duas → com as duas; a semente perturba o investimento em
partes por mil; dados em `bf-study-data/war-cal/qp1/seeds`):

| | −4 | −2 | 0 | +2 | +4 | diferença média |
|---|---|---|---|---|---|---|
| erro log. do PIB de 2022 | 0,810 → 0,754 | 0,774 → 0,770 | 0,773 → 0,797 | 0,772 → 0,780 | 0,800 → 0,793 | −0,007 |
| PIB do mundo, 2022 (trilhões) | 103,2 → 103,0 | 103,5 → 102,8 | 103,3 → 103,5 | 103,5 → 103,3 | 103,4 → 103,4 | −0,18 |
| população do mundo, 2025 (milhões) | 8.263 → 8.222 | 8.251 → 8.228 | 8.224 → 8.204 | 8.264 → 8.241 | 8.231 → 8.238 | −20 |

- **Placar e PIB não saem do ruído:** a diferença muda de sinal de um par para outro.
- **A população cai em 4 dos 5 pares,** cerca de 0,2 % na média. Cinco pares não bastam para afirmar que é
  efeito da regra (t de 2,6 contra o corte de 2,8 a 5 %).
- **O soldo é o que muda de forma estável:** em 1970 nenhum dos 45 países com exército paga menos de 15 % do
  soldo cheio, nos cinco pares. O menor é o Iraque, com 17 %, nas quatro sementes novas.

### O passo da paz, medido (chave `peace_budget_pace`, desligada)

A regra está em `docs/ai.pt-BR.md` ("O passo da paz"): em paz, o orçamento militar da IA anda no ritmo que a
IA5 aprovou, 0,5 ponto do PIB por ano. Aqui fica o que ela faz no jogo.

**A medida** (2026-12-23): perfil rd1 com e sem a chave, 5 pares de 60 anos e 3 pares de 101 anos. O critério
foi escrito antes de rodar. Fora do acaso é |t| > 2,8 com 5 pares e |t| > 4,3 com 3.

**Resultado: não passou.** Falhou na população em 1984 e no ritmo máximo. Por isso a chave fica fora do rd1.

| mundo | rd1 | com a chave | diferença | t |
|---|---|---|---|---|
| população em 1984 (mi) | 5.179 | 5.171 | −8,06 (−0,16 %) | −3,1 |
| PIB em 1984 (tri) | 46,19 | 46,49 | +0,30 | +4,7 |
| expectativa de vida em 1984 | 62,08 | 61,90 | −0,185 | −2,4 |
| dívida em 1984 (% do PIB) | 29,53 | 29,58 | +0,05 | +0,3 |
| bens militares em 1984 (% do PIB) | 0,919 | 1,208 | +0,29 | +18,1 |
| população em 2022 (mi), 3 pares | 8.065 | 8.052 | −12,2 | −1,1 |
| PIB em 2022 (tri), 3 pares | 103,3 | 103,6 | +0,36 | +1,7 |
| bens militares em 2022 (% do PIB), 3 pares | 0,875 | 1,272 | +0,40 | +35,7 |

**População: em 101 anos o resultado é inconclusivo.**
- Em 2025 os três pares dão −32,9, −11,5 e +8,6 milhões. Não dá para dizer se a perda de 1984 cresce, para ou
  volta.
- Em 1984, nos 5 pares, quase toda a perda é da URSS: −7,8 de −8,06 milhões. Ela tem menos nascimentos, e também
  menos mortes, mais renda e mais alfabetizados. A leitura provável é uma transição demográfica um pouco
  adiantada; a causa não foi isolada.
- Os mortos em guerra são os mesmos nos dois lados: 3 mil por rodada de 101 anos.

**Quem gasta** (bens e soldo, % do PIB, 5 pares, rd1 → com a chave):

| | 1930 | 1938 | 1950 | 1984 |
|---|---|---|---|---|
| Japão | 2,06 → 1,40 | 1,87 → 4,13 | 1,58 → 4,01 | 1,51 → 6,00 |
| Alemanha | 1,76 → 1,35 | 1,13 → 0,50 | 0,98 → 1,01 | 0,82 → 1,40 |
| Reino Unido | 1,94 → 1,64 | 1,86 → 1,62 | 1,65 → 2,01 | 1,05 → 1,81 |
| França | 2,47 → 2,04 | 2,17 → 2,01 | 1,78 → 2,05 | 1,96 → 1,94 |
| mundo | 1,74 → 1,36 | 1,71 → 1,49 | 1,39 → 1,51 | 1,17 → 1,48 |

- **O rearmamento dos anos 1930 não aparece.** Só o Japão se arma. Em janeiro de 1938 a meta alemã é de 0,3 a
  0,4 % do PIB e a francesa, de 1,3 %: falta motivo, e não ritmo.
- **O Japão chega a 6,1 a 6,6 % do PIB em bens militares em 2025.** A China é o seu maior rival em todos os anos
  desde 1931, e o poder relativo do Japão cai enquanto o dela fica parado. O dinheiro sai das outras compras
  do Estado: em 2021–25, bens militares +5,1 pontos do PIB e bens civis −4,5.

**Limites conhecidos:**
- **A parcela militar cresce com o orçamento entre dois planos.** A alavanca é uma parte do orçamento de bens. Se
  o orçamento cresce mais que o PIB, o gasto militar sobe junto, sem plano. No Japão, de janeiro de 1931 a
  julho de 1936, isso dá cerca de 0,6 ponto dos 3,4 que o gasto subiu (estimativa, uma rodada): 0,62 ponto por ano,
  contra 0,5 da regra.
- **A abertura de 1925:** o orçamento de bens da URSS mais que dobra entre janeiro e abril, e o gasto militar vai de
  1,9 a 6,1 % do PIB. Acontece também sem a chave, e mais forte.
- **Bolívia e Libéria, sem explicação:** em 2025, com a chave, a Bolívia termina com 2,8 milhões de pessoas a mais
  (+12 %) e a Libéria com 2,3 milhões a mais (+39 %), na média de 3 pares.

### O passo da paz com a distância e a tensão (PB1)

**Medidas com o defeito do fundo, corrigido no PR #737.** Acima da meta, a GV4 (`peace_budget_gap`) não deixava o
orçamento cair e contava a queda como gasto novo do fundo, pago por sobretaxa. A medida será refeita com a correção.

**A medida** (2026-12-23): perfil rd1, 5 pares de 60 anos, critério escrito antes. A `junta` liga `peace_budget_pace`,
`peace_budget_gap`, `history_agendas`, `agenda_tension` e `ai_land_demands`. **Reprovou pela população**, e
`peace_budget_pace` segue desligada.

| mundo em 1984, contra o rd1 | só a tensão | `junta` | tensão com peso 2000 |
|---|---:|---:|---:|
| população | −0,04 % (t −0,7) | **−1,22 % (t −21,8)** | **−1,28 % (t −29,8)** |
| PIB | −0,14 % (t −1,2) | +7,3 % (t +36,7) | +7,0 % (t +26,9) |
| alfabetizados | +0,03 % (t +0,5) | +3,3 % (t +41,2) | +3,3 % (t +57,8) |
| expectativa de vida | +0,07 % (t +0,9) | +3,0 % (t +37,9) | +2,9 % (t +30,8) |
| dívida (pontos do PIB) | +0,4 (t +4,9) | −8,2 (t −35,8) | −7,9 (t −33,9) |

- **De onde vinham o PIB e a dívida** (duas sementes, 1984): os impostos subiam 3,7 a 3,9 pontos do PIB e os bens
  militares só 0,5 a 0,6. O resto comprava bens civis e reduzia a dívida. Na França, o fundo cobrava 13 % do PIB
  para um orçamento militar de 1,7 a 1,9 %. Em 1,6 mil dos 2,2 mil planos com fundo, ele era maior que o orçamento
  militar inteiro.
- **A queda da população é de nascimentos** (duas sementes, acumulado até 1984): 163 a 174 milhões de nascimentos a
  menos e 101 a 113 milhões de mortes a menos. Que a causa seja a renda e a alfabetização maiores é hipótese.
- **O que se esperava e não veio:** a população devia cair cerca de 0,16 %, como com o passo da paz sozinho, e a Alemanha
  devia se armar mais nos anos 1930. Em 1938 ela gasta 0,88 % do PIB com a `junta` e 1,13 % no rd1. Só o
  Japão se arma: 8,8 % contra 1,9 %.

### O teto do depósito (D2, chave `depot_cap`, desligada)

Aprovada pelo orquestrador como chave própria, separada da OB1. **Fica desligada, no jogo e no perfil
rd1**, por dois motivos: com o valor de hoje as potências compram bem menos do que compravam na vida
real ("O teto contra a compra real", abaixo), e em 101 anos o mundo termina com cerca de 5 % menos
gente e 3 a 4 % menos PIB (`rules-together.pt-BR.md`, "As quatro chaves de guerra").

**O defeito medido:** toda a sobra do teto militar acima das necessidades vira equipamento no
depósito, sem limite. Só o desgaste (2 ‰ por semana) o segura, em cerca de dez anos de compras.

**A regra** (`war::system::depot_room`):
- O depósito de cada bem para de receber compras em `depot_cap.stock_mille` por mil do que as
  formações em pé (sem os convocados) têm desse bem quando completas. Em 1000 ‰ é um segundo
  equipamento do exército.
- É por bem: o que já está cheio não impede a compra do que falta. A última compra vai só até o
  teto.
- O dinheiro não gasto fica no Tesouro, onde as regras do orçamento o usam. Não passa para os
  outros bens do depósito.
- A munição não é equipamento, é consumo. O teto dela é `depot_cap.ammo_weeks` semanas do que as
  formações em pé gastam em guerra: as de terra ao ritmo do combate (`combat_ammunition`, 10 vezes
  o treino), as de mar e ar ao do treino. O consumo da semana continua comprado à parte.
- O teto da munição conta também **quem uma mobilização chamaria hoje** (`depot_cap.ammo_called`,
  decisão do dono de 2026-12-22): a reserva, sem passar de quem o depósito arma (`call_up_by_kit`) e
  de quem ainda pode vestir farda (`call_up_from_all`, `essential_men`), como infantaria da primeira
  geração. Os já convocados contam do mesmo jeito, e o teto não cai enquanto eles se apresentam. O
  teto do equipamento não muda.
- Um bem que nenhuma formação guarda nem dispara tem teto zero.

**O que já passa do teto escoa aos poucos.** Nada é apagado nem vendido. O excesso (de um jogo
salvo antigo, de tropa dispensada, de encomenda cancelada, de lei que encolhe o exército) sai por
três caminhos:
- o desgaste, 2 ‰ por semana, cerca de 10 % ao ano: sem uso, a metade em 6 a 7 anos (conta, não
  medida);
- a reposição das formações em pé e as encomendas, que tiram do depósito antes de comprar;
- a convocação, que leva equipamento (com `call_up_by_kit`, na hora).

O processo real também é gradual: o excedente de uma guerra fica anos nos arsenais (sem fonte
lida). O teto corta só a entrada.

**Valores (fila de calibração):**
- `stock_mille: 1000`, valor de desenho.
- `ammo_weeks: 4`. São os "30 dias de suprimento" citados como referência de estoque na Guerra
  Fria ([Nielsen, "The Art of Logistics – Part Two", *European Security & Defence*,
  15/06/2023](https://euro-sd.com/2023/06/articles/32281/the-art-of-logistics-part-two/), que diz
  não saber a origem do número). Para os exércitos de 1925 é valor de desenho: a fonte não os cobre.

**Limite sem a MU1:** sem a chave `depot_ammunition` (abaixo; ligada no rd1), nenhuma regra tira munição do depósito
no combate. O suprimento da frente lê só a munição que o mercado entregou na semana (`war::fight`), com
ou sem a D2.

**A medição** (2026-12-21, 101 anos, perfil rd1 de antes da EW2; dados em
`bf-study-data/war-cal/rd1/d2ammo`). Dólares do jogo; depósitos a preço de base em 1º de janeiro;
gasto em bens militares, sem o soldo. A terceira coluna soma as duas chaves da OB1
(`peace_army_budget` e `call_up_by_kit`), ainda com o corte de janeiro de uma vez só.

| | sem | D2 | OB1 + D2 |
|---|---|---|---|
| hash final | 048e77ea | afcae609 | d5d194a6 |
| depósitos do mundo, 1939 (bilhões) | 452 | 38 | 38 |
| depósitos do mundo, 1985 | 2.474 | 139 | 157 |
| depósitos do mundo, 2022 | 7.269 | 226 | 251 |
| dos quais munição, 1939 / 2022 | 131 / 2.015 | 5 / 18 | 5 / 14 |
| bens militares do mundo, 1939 (% do PIB) | 1,26 | 0,46 | 0,46 |
| bens militares do mundo, 1985 | 1,15 | 0,40 | 0,39 |
| bens militares do mundo, 2022 | 1,00 | 0,31 | 0,36 |
| empregos na munição, 1939 / 2022 (mil) | 2.087 / 2.094 | 1.035 / 528 | 1.020 / 489 |
| dívida pública do mundo, 2022 (% do PIB) | 12,9 | 10,2 | 11,6 |
| PIB do mundo, 2022 (trilhões) | 113,4 | 111,0 | 103,1 |
| PIB da França, 2022 (trilhões) | 14,6 | 14,6 | 5,9 |
| maior convocação francesa, 1985 (milhões) | 21,3 | 21,4 | 1,1 |
| crises / guerras / coloniais | 4 / 8 / 5 | 4 / 7 / 4 | 5 / 8 / 5 |
| primeiro teste nuclear, Japão / China | 1956 / 1969 | 1954 / 1968 | 1958 / 1971 |

- O gasto militar cai a menos da metade: a maior parte dele era estoque sem uso. O que resta em
  1939 pode ficar baixo demais (dependência da calibração, junto com `stock_mille`).
- A guerra do Japão contra a Coreia vem quando a mobilização coreana chega a 200. Ela sobe cerca de
  10 por ano até 1941 e depois 1 por ano. Na segunda coluna a subida rápida para em 1937, e em 2025
  ela está em 177: a guerra não chega. Por que para antes não foi rastreado.
- A convocação francesa só muda com `call_up_by_kit`: o teto do depósito sozinho não a limita.
- O PIB menor da terceira coluna é quase todo da França. Nas duas primeiras, o PIB francês e o
  capital à espera de investimento saltam depois de cada guerra da Argélia (1965, 1975, 1985), com 12
  a 21 milhões de convocados; na terceira, com cerca de 1 milhão, não saltam. O mecanismo não foi
  rastreado.

**De que é feita a queda** (as mesmas rodadas; conta em `stock.py`, na pasta dos dados). A compra para o
depósito é o que ele cresceu no ano mais o desgaste do que já guardava, a preço de base; o resto é o
consumo e a reposição das formações.

| bens militares do mundo, % do PIB | 1939 | 1970 | 2010 | 2021 |
|---|---|---|---|---|
| sem: para o depósito | 0,84 | 0,65 | 0,81 | 0,74 |
| sem: o resto | 0,42 | 0,29 | 0,25 | 0,26 |
| D2: para o depósito | 0,06 | 0,04 | 0,03 | 0,01 |
| D2: o resto | 0,40 | 0,31 | 0,27 | 0,28 |

- A D2 tira só a compra de um estoque que não parava de crescer. A reposição do que se usa fica igual,
  também porque as necessidades são compradas antes do depósito.
- Nas rodadas de 2026-12-22 (perfil rd1 novo) o gasto militar do mundo em 2022, com o soldo, cai de 1,32
  para 0,77 % do PIB. O mundo real gastou 2,2 % ([SIPRI, *Trends in World Military Expenditure,
  2022*](https://www.sipri.org/sites/default/files/2023-04/2304_fs_milex_2022.pdf)). A distância já existia
  e o estoque a escondia em parte: o que falta é gasto com as forças em pé (soldo, consumo, reposição,
  modernização), que é calibração à parte.

**Item futuro, sem código:** a obsolescência por geração. Hoje o equipamento do depósito não tem
idade: a arma de 1925 serve à formação de 1985. O real seria o depósito envelhecer com a geração
que o exército usa.

**Para onde vai o dinheiro que o teto libera** (2026-12-22, perfil rd1 de 92 chaves, com e sem
`depot_cap`; dados em `bf-study-data/war-cal/rd1/prof94`, `fisc.txt` e `split.py`). Diferença entre as
duas rodadas, em pontos do PIB por ano, média da década; o saldo positivo abate dívida ou vira caixa.

| | bens militares | bens civis | obras | serviços | receita | saldo |
|---|---|---|---|---|---|---|
| Turquia, 1930–39 | −3,60 | −0,14 | +1,21 | +0,05 | −0,17 | +2,55 |
| Turquia, 1940–49 | −4,50 | −1,64 | +3,71 | +0,93 | −0,28 | +1,28 |
| Turquia, 1950–59 | −3,95 | −5,25 | +3,14 | +2,06 | −2,18 | +1,88 |
| Turquia, 1960–69 | −2,23 | −6,28 | +0,42 | +2,12 | −4,54 | +1,46 |
| URSS, 1930–39 | −1,17 | −1,86 | +1,08 | +2,04 | −0,06 | −0,14 |
| URSS, 1950–59 | −0,98 | −0,38 | −0,02 | +1,00 | +0,07 | +0,42 |

- **Ninguém escolheu esse destino.** O `ai_budget` continua reservando a fatia militar pela ameaça. O que
  o depósito cheio não deixa comprar fica no Tesouro, e a regra comum do orçamento o leva primeiro à
  dívida, depois às obras, ao custeio delas e, por fim, a imposto menor.
- **A Turquia sem o teto fica presa.** Ela põe cerca de 5 % do PIB por ano no depósito de 1930 a 1956 e
  deve 48 % do PIB em 1930. Não sobra para obra pública, e o país passa de 1930 a 1961 com as mesmas 5
  escolas. Com o teto são 22 escolas em 1940, 224 em 1950 e 601 em 1960.
- **Na URSS a mudança é de grau.** O teto libera perto de 1 ponto do PIB, que vai quase todo a serviços; em
  1950 são 1.020 escolas em vez de 520.
- **A trava das escolas não é só do depósito.** Na base sem o teto, 39 dos 121 países que tiveram ao menos
  1 milhão de habitantes por 20 anos partem de menos de 70 % de alfabetizados e passam 20 anos ou mais sem abrir escola.
  Em 11 deles o depósito leva 3 % do PIB ou mais; em 6, de 1 a 3 %; em 22, menos de 1 %. Nos 39 o caixa fica
  perto das 13 semanas da reserva, acima das quais a obra pública começa.
- **Países sem formação nenhuma também compram para o depósito.** São 85 que passam 5 anos ou mais sem
  um soldado; em 22 deles a compra leva 1 % do PIB ou mais nesses anos (Nepal 9,4 %, Afeganistão 9,1 %, Guatemala 8,3 %). Somados,
  fazem 4 % dos bens militares do mundo em 1930 e 17 % em 2022. Com o `depot_cap` o teto deles é zero.

**A IA que baixa a própria fatia quando o depósito enche: tentada e abandonada (MU2).** Decisão do dono de
2026-12-22 (MU3, opção B). A regra media quanto do teto militar o país encomendava e, em paz, levava a fatia
até ali. Foi escrita e medida, e não entrou no jogo. Uma rodada de 101 anos cada, perfil rd1 de 92 chaves:

| | rd1 | `depot_cap` e MU1 | `depot_cap`, MU1 e MU2 | faixa do rd1 |
|---|---|---|---|---|
| população do mundo, 2025 (milhões) | 8.224 | 7.792 | 8.040 | 8.234–8.263 |
| PIB do mundo, 2022 (trilhões) | 103,34 | 100,06 | 101,54 | 103,00–104,95 |
| PIB por pessoa | 12.828 | 13.058 | 12.865 | |
| alfabetizados no mundo, 2022 (%) | 79,4 | 82,4 | 81,2 | |
| alfabetizados na Turquia, 1970 (%) | 33 | 54 | 33 | |

- **Por que não segue:** com a `ai_budget`, fatia militar menor vira cesta civil maior, e não escola. Sem a
  MU2 o dinheiro que sobra fica no Tesouro, e o Tesouro cheio abre escola. A MU2 desfaz o ganho de
  alfabetização da Turquia, do Afeganistão, do Sião e do Iraque.
- **A população menor com o teto não é pobreza:** a alfabetização chega antes e a fecundidade cai antes. O PIB
  por pessoa sobe.
- **Para quem voltar ao assunto:** o que falta é escolher o destino da sobra, e não baixar a fatia.

#### O teto contra a compra real (2026-12-23)

Compra de equipamento em % do PIB. A coluna real é conta: a parte do equipamento no gasto militar vezes
o gasto em % do PIB. As do jogo são os bens militares de julho em ritmo anual, mediana de cinco sementes
de 60 anos no perfil rd1 com `schools_on_account`; a do teto tem também `depot_ammunition`.

| | real 1975 | real 1984 | jogo sem teto, 1975 / 1984 | jogo com teto, 1975 / 1984 |
|---|---|---|---|---|
| Estados Unidos | 1,0 a 1,2 | 1,6 | 0,31 / 0,30 | 0,20 / 0,18 |
| Reino Unido | 1,0 | 1,4 | 1,10 / 1,02 | 0,62 / 0,60 |
| França | sem fonte | cerca de 1,6 (a) | 3,47 (b) / 1,67 | 2,96 (b) / 0,67 |
| Alemanha (real: Ocidental) | 0,5 | 0,5 | 0,83 / 0,70 | 0,10 / 0,19 |

(a) Inclui pesquisa, arma nuclear e infraestrutura; a OTAN não publica a parte francesa. (b) Ano de guerra
na Argélia no jogo.

- **O teto corta demais.** Sem ele, em 1984, a França e a Alemanha ficam perto do real e o Reino Unido
  cerca de um quarto abaixo; com ele, os três ficam em menos da metade. O Reino Unido é a comparação mais limpa, porque tem no jogo a tropa
  que tinha (332 mil soldados em 1984, contra 336 mil).
- **O jogo conta mais coisas que a OTAN:** munição, combustível, comida, roupa e remédio da tropa entram
  nos bens militares. A falta real é maior que a da tabela.
- **Os Estados Unidos ficam baixos com e sem o teto,** porque o exército do jogo é pequeno: 335 mil
  soldados em 1984, contra 2,24 milhões. A causa está em estudo.
- **O depósito não cresce sem fim sem o teto.** O desgaste o mantém proporcional à economia: a munição
  guardada no mundo fica entre 1,1 e 1,5 % do PIB de 1930 a 1984.
- **Um teto mais alto não foi medido.** Como a reposição acompanha o desgaste, a compra deve subir na
  proporção de `stock_mille` (hipótese). O valor fica para a calibração.

Fontes: OTAN, comunicado de dezembro de 1975 (1975-018), tabelas II e V, e de dezembro de 1985 (1985-025),
tabelas II, IV e V; Estados Unidos, OMB, *Historical Tables*, ano fiscal de 2021, tabelas 3.1, 3.2 e 9.4;
Senado francês, relatório 69 (1984-85), tomo 45, títulos V e VI. São números citados; nenhuma série
entrou no repositório.

### A munição do depósito (MU1, chave `depot_ammunition`, ligada no perfil rd1)

Decisão do dono de 2026-12-22, ligada no perfil rd1 em 2026-12-23 (DA1). O teto do depósito
(`depot_cap`, D2) continua fora, pelo efeito dele na população (`rules-together.pt-BR.md`).

**O defeito.** A frente só tem a munição que o mercado entregou na semana. Um país bloqueado, com o
depósito cheio, luta a um quarto da força (`supply_floor`) já na primeira semana.

**A regra** (`war::system::draw_ammunition`):
- Em guerra, o depósito entrega o que faltou: o pedido de munição da semana menos o que o mercado
  entregou. O que foi comprado para o próprio depósito não conta como pedido da frente. Em paz o
  treino não saca.
- O suprimento da frente passa a ser (entregue + sacado) ÷ pedido, no máximo 1. A rota até a frente
  (`supply_path`) continua multiplicando.
- **Gradual:** com menos de uma semana de combate em estoque, o depósito entrega a falta × (estoque ÷
  uma semana). A frente enfraquece ao longo de semanas. É valor de desenho, sem fonte.
- A reposição é a da D2: a sobra do teto militar, até `ammo_weeks`.
- Sem campo novo no save. A aba Forças mostra, na guerra, quanto o mercado entrega e por quantas
  semanas o depósito cobre a falta (`ammunition_reading`).

**Limite conhecido:** com o mercado zerado o estoque abaixo de uma semana some em uma ou duas semanas;
a queda é mais lenta quando o mercado ainda entrega uma parte.

**Medida** (mesmas rodadas da CV1). Munição entregue sobre a pedida na guerra, em %. As duas primeiras
colunas são só o mercado; as outras, mercado e depósito.

| | sem `depot_cap` | `depot_cap` | `depot_cap` e MU1 | três |
|---|---|---|---|---|
| China, 1933 | 26 | 18 | 100 | 100 |
| China, 1936 | 33 | 17 | 100 | 100 |
| Bélgica, 1951 | 39 | 32 | 96 | 92 |
| França, 1965 | 32 | 29 | 87 | 81 |
| França, 1975 | 38 | 21 | 64 | 64 |
| França, 1985 | 42 | 18 | 54 | 48 |

- **O mercado entrega menos da metade do que os exércitos maiores pedem**, em todas as rodadas. Se falta
  fábrica, insumo ou tempo para a indústria reagir não foi estudado (fila de calibração).
- O depósito francês abre com 25 a 30 vezes o pedido da primeira semana e acaba quase vazio: o pedido
  cresce com a convocação.
- Quem começa sem depósito não ganha nada: o Congo de 1951 fica em 28 %.
- A duração das guerras é a mesma em todas as rodadas, 8 semanas de combate no máximo. Baixas e
  território não foram comparados.

**O teto que conta os convocáveis** (`depot_cap.ammo_called`, regra na D2). Medida de 2026-12-22: perfil rd1
de 94 chaves com `depot_cap` e MU1, uma rodada de 101 anos cada; dados em `bf-study-data/war-cal/ammo-called`.
Munição entregue sobre a pedida nas semanas de guerra, e semanas com menos da metade.

| | só as formações em pé | com os convocáveis |
|---|---|---|
| Bélgica, 1951 | 90 %, 0 | 100 %, 0 |
| França, 1965 | 81 %, 1 | 100 %, 0 |
| França, 1975 | 56 %, 4 | 100 %, 0 |
| França, 1985 | 44 %, 5 | 100 %, 0 |
| Argélia, 1985 | 60 %, 2 | 58 %, 2 |
| Congo, 1951 | 30 %, 7 | 29 %, 7 |
| Japão, 2009 | sem guerra nesta rodada (52 %, 4 na medida anterior) | 100 %, 0 |
| Coreia, 2009 | sem guerra nesta rodada (23 %, 7 na medida anterior) | 27 %, 7 |

O custo é pequeno. Compra de munição para o depósito, em % do PIB do ano:

| | mundo, em pé | mundo, com os convocáveis | França, em pé | França, com os convocáveis |
|---|---|---|---|---|
| 1930 | 0,006 | 0,032 | 0,010 | 0,058 |
| 1939 | 0,009 | 0,035 | 0,013 | 0,061 |
| 1970 | 0,004 | 0,012 | 0,005 | 0,020 |
| 2008 | 0,002 | 0,008 | 0,002 | 0,010 |
| 2022 | 0,002 | 0,006 | 0,002 | 0,009 |

- O maior custo entre os cinco países lidos é o soviético, 0,10 % do PIB em 1930. O estoque de munição do
  mundo em 1939 passa de 0,06 para 0,20 % do PIB.
- **O Congo e a Coreia continuam sem munição.** O teto não é o que os segura; a causa não foi estudada.
- População, PIB e alfabetização não foram comparados nesta medida: com uma rodada de cada lado não se
  separa a regra do acaso.

### Sem exército, sem encomenda (AE1 A, chave `no_army_no_orders`, desligada)

**O defeito.** O país sem nenhuma formação recebe a mesma meta militar dos outros (`war::budget`), e, como
não tem necessidade a pagar, o teto militar inteiro vira compra para o depósito. No rd1 de 92 chaves, 85
países passam cinco anos ou mais sem um soldado, e em 22 deles o depósito leva 1 % do PIB ou mais (Nepal
9,4 %).

**A regra** (`war::CountryWar::without_forces`). Vale em paz, para o país sem formação, sem encomenda na
fila e sem mobilização:
- não compra para o depósito;
- com `ai_budget`, a meta militar da IA é zero, e a fatia desce no ritmo de sempre (`cut_share`);
- o que já está no depósito fica e se desgasta.

**Em guerra nada muda.** Quem perdeu a última formação continua comprando e podendo encomendar. Em paz, uma
encomenda de tropa reabre a compra na mesma semana e a meta na revisão seguinte.

**Medida** (2026-12-22, perfil rd1 de 92 chaves, uma rodada de 101 anos cada; dados em
`bf-study-data/war-cal/ae1`). A terceira coluna é a opção C (abaixo), medida então como variante de
estudo: corta a compra e deixa a meta militar como estava. As linhas "sem exército" somam os países sem nenhum soldado no ano
(105 em 2022).

| | sem | a regra | só a compra cortada |
|---|---|---|---|
| gasto militar, sem exército, 2022 (% do PIB) | 1,50 | 0 | 0 |
| parte deles nas compras militares do mundo, 2022 (%) | 17,5 | 0 | 0 |
| bens militares do mundo, 2022 (% do PIB) | 0,90 | 0,76 | 0,81 |
| escolas, sem exército, 1970 | 533 | 521 | 2.333 |
| alfabetizados, sem exército, 2022 (%) | 70,9 | 72,9 | 81,6 |
| alfabetizados no Nepal, 2022 (%) | 48 | 60 | 77 |
| PIB do mundo, 2022 (trilhões) | 103,34 | 103,31 | 102,60 |
| população do mundo, 2025 (milhões) | 8.224 | 8.274 | 8.070 |

- **O dinheiro muda de lugar conforme a meta.** Com a meta em zero a fatia passa para a cesta civil do Estado.
  Só com a compra cortada ele fica no Tesouro, e o Tesouro cheio abre escola. É o mesmo efeito da MU2 (acima).
- Cinco sementes do rd1 dão população de 8.224 a 8.264 milhões e PIB de 103,2 a 103,5 trilhões. A regra fica
  na borda da faixa; a variante sai dela, com menos gente e mais alfabetizados.
- Qual versão entra no perfil depende da medida junto com `schools_on_account`.

**Limites conhecidos:**
- O país da IA sem exército não levanta um sozinho: a encomenda da IA só repete tipos que o país já tem. É a
  parte B da AE1 (`founding_army`).
- A encomenda só vira tropa se o país puder equipar o tipo. Em 1925 só 18 países têm a tecnologia da
  infantaria (`machine_gun`): a Polônia que perdesse o exército encomendaria e não levantaria nada. Já era
  assim; `equip_abroad` abre a compra no exterior.
- País que escolhe não ter exército não é um caso à parte (AE1b, decisão do dono de 2026-12-22): para o jogo
  ele é igual ao que nunca teve.

### Só a compra cortada (AE1 C, chave `no_army_no_purchases`, desligada)

Decisão do dono de 2026-12-23. É a primeira metade da AE1 A: o mesmo país, em paz, não compra para o depósito,
mas a meta militar da IA dele fica como estava. O dinheiro que não vira arma fica no Tesouro e segue as regras de
qualquer caixa: abate dívida, permite baixar imposto ou abre escola. Com as duas chaves ligadas vale a AE1 A,
que também leva a meta a zero.

**O que falta antes de ir ao perfil.** Na medida de 2026-12-22 (tabela acima) esta variante terminou fora da faixa
de cinco sementes: 8.070 milhões de pessoas em 2025, contra 8.224 a 8.264, e PIB de 102,6 trilhões em 2022, contra
103,2 a 103,5. A chave só vai ao dono depois de uma rodada de 101 anos com o código de hoje, com nascimentos e
expectativa de vida ao lado, que diga se o resultado se repete.

### O exército do país novo (AE1a, chave `founding_army`, desligada)

**O defeito.** Quem nasce de uma revolta tem a tropa da sua guerra (`war::colonial::birth_forces`). Quem sai
por acordo nasce sem um soldado, e nada no jogo levanta um exército do zero: a parcela em paz é medida no
primeiro janeiro, dá zero, e fica zero para sempre. No rd1 de 94 chaves, 105 dos 151 países de 2022 não têm
soldado.

**A regra** (`war::founding`), em dois passos, nenhum de uma vez:
1. **Herança.** Na semana seguinte à saída por acordo, a colônia leva a sua parte da tropa colonial terrestre da
   metrópole, com o equipamento. A parte é a da população da colônia na de todas as colônias da metrópole. O que ela
   leva sai da metrópole. Onde não havia tropa colonial, o país começa do zero.
2. **Crescimento por turma.** A meta é a **mediana da parcela sob as armas dos países com exército e a mesma lei
   militar** (decisão do dono de 2026-12-22), medida uma vez, no primeiro janeiro do país. A parcela é a tropa
   terrestre em paz sobre os homens em idade militar. A cada janeiro entra uma turma: a que a lei de conscrição
   chama ou, sem ela, um sétimo da meta, que é o tempo de serviço do voluntário (`volunteer_months: 84`).

**O orçamento manda.** A turma passa pelo mesmo teto dos outros exércitos (`budget`, OB1). Quem não pode pagar
fica abaixo da meta. A primeira turma forma infantaria da primeira geração, se o país puder equipar o tipo; chega
sem treino e sem equipamento, e o equipamento se compra como reposição.

**Grupos da mediana** (`founding.laws`): serviço voluntário, seletivo (300) e universal (800). Um grupo com
menos de cinco países (`least: 5`, valor de desenho) usa a mediana de todos os exércitos. Só contam países que já
existiam em 1925: o país novo segue uma dessas medianas e contá-lo repetiria o mesmo número.

**Limites conhecidos:**
- Os países de 1925 sem exército nos dados não ganham um por esta chave. É a parte B1, dado com fonte atrás de
  `forces_1925_minor`.
- País que escolhe não ter exército não é um caso à parte (AE1b, acima).
- A herança só leva tropa terrestre. Navios e aviões ficam com a metrópole.

**Medida** (2026-12-22, perfil rd1 de 94 chaves, uma rodada de 101 anos de cada lado; dados em
`bf-study-data/war-cal/ae1/founding`). "Países novos" são os que não existiam em 1925 e têm PIB no ano.

| | 1950 | 1970 | 1990 | 2022 |
|---|---|---|---|---|
| países novos | 27 | 50 | 64 | 71 |
| com soldado, sem a regra | 0 | 1 | 1 | 2 |
| com soldado, com a regra | 27 | 50 | 64 | 71 |
| soldados deles por mil habitantes, com a regra | 6,9 | 7,5 | 8,5 | 9,8 |
| bens militares deles, sem a regra (% do PIB) | 1,91 | 1,08 | 1,30 | 1,15 |
| bens militares deles, com a regra (% do PIB) | 2,45 | 1,50 | 1,64 | 1,36 |
| soldados do mundo, sem a regra (milhões) | 9,5 | 12,7 | 17,2 | 21,9 |
| soldados do mundo, com a regra (milhões) | 9,6 | 13,4 | 19,3 | 27,5 |

- **O exército cresce em poucos anos.** O Senegal nasce em 1962 e passa de 0,9 para 5,8, 8,2 e 9,3 soldados por mil
  habitantes em três janeiros, porque a lei universal chama classes inteiras. O Quênia, de 1977, leva cinco anos
  para ir de 0,2 a 3,8.
- A folha do Estado dos países novos vai de 1,26 para 1,53 % do PIB em 2022, e a dívida de 15,6 para 16,2 %.
- Os soldados dos países de 1925 não mudam (21,87 e 21,86 milhões em 2022).
- **O grupo pequeno aparece no jogo.** A lei seletiva tem só dois ou três países com exército o século inteiro. O
  país novo com essa lei usa então a mediana de todos (3,3 a 3,5 % dos homens em idade militar, 40 países). A do
  serviço voluntário fica entre 0,8 e 1,2 % (9 ou 10 países) e a do universal em 5,1 % (28 ou 29).
- **O nível vem de 1925.** A parcela em paz de cada país é a de 1925, corrigida pela lei; a mediana a repete, e
  o Congo chega a 621 mil soldados em 2022. O nível é a decisão da AE1a, e não foi conferido com uma fonte de
  soldados por país de hoje.
- População, PIB e alfabetização não foram comparados: com uma rodada de cada lado não se separa a regra do acaso.
- Os 36 países ainda sem soldado em 2022 são de 1925: a parte B1.

## Encomenda de forças (fatia A2)

O jogador encomenda tropas, navios e aviões; o Estado paga com o teto militar, logo depois das
necessidades. Código em `war/system.rs` (`place_orders`, `deliver`), estado em
`CountryWar::queue`; prazos em `data/military/peace.ron`.

**Ordem dentro do teto:**
1. necessidades (consumo e reposição);
2. **encomendas**, na ordem em que foram feitas;
3. modernização;
4. reserva de guerra (depósito).

A encomenda consome a sobra que antes ia para o depósito. Com o teto curto, ela espera: a
encomenda não corta a reposição das formações que já existem.

| Peça | Como é na vida real | No jogo | Muda a simulação? |
|---|---|---|---|
| Divisão nova | chamam-se classes de recrutas ao longo de meses; o treino básico vem depois, e a divisão fica pronta em cerca de um ano | os homens se apresentam por classe: a cada semana 1/12 do pedido (`raise_weeks` = 12), sem treino e sem equipamento. O treino sobe pelas semanas do tipo, e o equipamento sai do depósito e da reposição | sim: tira homens do trabalho e pede equipamento à indústria |
| Exército encomendado e lei | o tamanho em paz segue a lei e o orçamento; uma expansão decidida fica | as formações encomendadas (`raised`) ficam fora da regra de janeiro, que só ajusta o exército de paz | sim: as tropas encomendadas não somem no ano seguinte |
| Navio | lançado no estaleiro, fica de 1 a 3 anos na carreira e entra em serviço inteiro (contratorpedeiro 1 ano, cruzador 2, encouraçado e porta-aviões 3) | o equipamento é comprado a cada semana, na parte do pedido inteiro sobre as semanas de construção (`build_weeks`), e fica "em construção". Os navios do pedido são construídos lado a lado e entram juntos, inteiros, ao fim das semanas de construção, com a tripulação sem treino | sim: é demanda aos estaleiros por anos, antes de haver navio |
| Avião | encomendado em lote, entregue em meses | comprado como o navio, em 26 semanas, mas sai da linha avião a avião | sim |
| Depósito | o estoque paga a encomenda, mas não apressa o estaleiro | o depósito paga primeiro a parte da semana; a construção leva o mesmo tempo | sim: gasta o estoque antes de comprar |
| Cancelar | o casco inacabado vira sucata ou estoque | o que foi construído vai ao depósito; os homens já chamados ficam | sim |
| Dissolver e dar baixa | a divisão desmobilizada manda os homens para a reserva e as armas para o depósito; o navio sai de serviço e vai para a frota de reserva | `DisbandForces` tira elementos inteiros de uma formação: o equipamento deles vai ao depósito, e os homens de uma formação encomendada vão à reserva. A formação do exército de paz volta ao tamanho de paz no janeiro seguinte; os reservistas chamados voltam por `Mobilize` | sim: menos soldados no trabalho e menos consumo; o depósito guarda o equipamento |
| Geração | o navio segue o projeto de quando foi lançado | a geração é a mais nova que o país sabe equipar na primeira semana paga, e fica | não |

**Gradual ou por coorte.** O soldado é gradual (classe por classe), e o navio e o avião são por
coorte: um navio pela metade não luta. A diferença importa, porque metade do dinheiro de um
encouraçado não dá meio encouraçado no mar. A aba mostra o estoque intermediário: as encomendas,
quantos elementos já foram entregues e quanto do equipamento está em construção.

**Hash.** Sem encomendas, o hash é o da fatia A: a fila vazia e o `raised` falso não entram no
hash.

**Dependência: o teto da alavanca D3.** Hoje o teto é a parte militar da cesta (fatia A). Quando a
alavanca das compras do Estado entrar (thread da demografia e do ensino), as encomendas passam a
ler o teto de `public::military_room(m)`, que o jogador decide, e mais nada muda aqui.

**Falta no rascunho:**
- a tela (lista de encomendas na aba Forças, com a encomenda e o cancelamento) e o teste de
  comandos do jogador;
- a rodada de 101 anos com encomendas de teste e a CPU.

## Composição das forças (atrás de `war`)

Os exércitos mudaram de composição devagar, divisão a divisão, e mesmo no auge a parcela
motorizada ou blindada ficou pequena:

| | 1939–40 | 1943–44 |
|---|---|---|
| Alemanha | ~14 % das divisões (6 panzer e 8 motorizadas ou ligeiras de 98 a 103) | 52 de 322 em nov/1943, ~16 % |
| França, mai/1940 | ~13–16 % (7 DIM, 3 DLM e 3 DCR, mais 5 DLC meio a cavalo, de ~83–94) | — |
| EUA | fim de 1942: 5 motorizadas e 14 blindadas de 73, ~26 % | 16 blindadas de 89, ~18 % |
| URSS | — | 6 exércitos de tanques; o cavalo ainda fazia cerca de metade do transporte |

Fontes:
- "Horses in World War II" (Wikipedia);
- ww2-weapons.com, ordens de batalha de 1º de setembro de 1939;
- "Cavalry Corps (France)" (Wikipedia) e littlewars.se;
- GlobalSecurity, US Army divisions WWII;
- hgw-davie, motor vehicles in the Red Army.

**A regra.** Uma vez por ano, em janeiro, a infantaria troca de equipamento rumo a uma parcela-alvo
dos homens de terra sobre rodas e em lagarta (`peace.ron`, `composition`). Os alvos por geração
de equipamento são valores de desenho; a calibração ajusta os números, e a estrutura fica:

| Geração | Sobre rodas | Em lagarta | De onde vem |
|---|---|---|---|
| 0, a de 1925 | 150 por mil | 50 por mil | dentro da faixa de 13 a 26 % das fontes acima |
| 1, armas em série | 300 por mil | 100 por mil | meio caminho |
| 2, mísseis guiados (de ~1960) | 650 por mil | 350 por mil | os exércitos grandes todos sobre rodas ou lagartas (as divisões ROAD de 1961 do exército americano, com a infantaria mecanizada) |

O alvo é o da geração mais nova do equipamento da infantaria que o país faz.

- **Ritmo.** No máximo 20 por mil dos homens de terra por ano, uma turma de equipamento, e só para
  os tipos que o país sabe equipar.
- **O exército não cresce.** Os homens saem da infantaria com o treino que tinham. O equipamento
  que o tipo novo usa vai junto, e o resto vai para o depósito. A parte de cada formação é arredondada
  sozinha: com a chave `conversion_keeps_men` (desligada) chega ao tipo novo o que saiu do antigo; sem
  ela chega o que foi pedido, com até alguns milésimos de elemento a mais ou a menos por conversão.
- **Pagamento.** A conversão é paga com a sobra do teto militar, depois das necessidades e das
  encomendas, na mesma ordem da A2. Em guerra ela continua, se o teto paga, como a Alemanha e os
  EUA fizeram.
- **Quando falta.** Sem dinheiro ou sem veículo no mercado, a formação fica em conversão com
  equipamento parcial. A tela conta as semanas paradas e diz o motivo.
- **Decisão do jogador** (`GameCommand::SetComposition`, aba Forças): "Regra histórica" ou "Fixado
  pelo governo", com as duas parcelas. A mesma mecânica converte até o alvo fixado. A encomenda
  da A2 continua sendo o caminho para formação nova.
- **Duas contas.** O alvo conta os homens pelo tipo da formação, para não pedir duas vezes. A parcela
  que vale para a geração do exército e para a tela conta cada formação pelo equipamento que
  tem (`composition::equipped`): convertida sem caminhão, ela anda a pé.

**Fica para a fase 6:** a parcela-alvo responder à ameaça (corrida armamentista). A encomenda de
navios e aviões já responde (FN17, abaixo).

## A IA encomenda navios e aviões (item 11; desenho do orquestrador, 2026-11-23)

Em paz, só o exército de terra seguia os homens em idade. A frota e a aviação ficavam com os
elementos de 1925 e só trocavam de geração, e a sobra do teto militar comprava bens para o
depósito.

**A regra** (`war::ai_orders`, atrás de `war`):
- Cada janeiro, um país sem jogador transforma `share` de um ano da sobra do teto sobre as
  necessidades (o que iria ao depósito) em encomendas de navios e aviões. A fila é a A2, a
  mesma do jogador.
- **Mar e ar** dividem o dinheiro por uma regra só para todos. O mar pesa mais com a parcela
  dos estados da metrópole com porto e com a gente nas colônias (`sea_base`, `sea_coast`,
  `sea_colonies`, `air_base`). A tabela por país é calibração e fica fora.
- **Dentro de cada serviço,** a encomenda mantém a forma que a força tem: cada tipo pela sua
  parcela do valor do serviço, na geração mais nova que o país sabe equipar, sem encomenda nova
  de um tipo que já tem uma aberta.
- **Os tetos dos tratados em vigor** (`ai_orders::caps`) limitam o que limitam: navios capitais e
  porta-aviões por tonelagem (Washington, 1922) e homens (Versalhes, art. 160). Honrar é o padrão.
- **VALORES DE DESENHO, sem fonte.** Não há página aqui para a divisão do gasto militar por
  serviço.
- **`share` = 0 no dado:** o mecanismo, os tetos e a tela entram, e nada muda, até o teto militar
  ser recalibrado.
- **Tela:** as encomendas da IA aparecem na mesma lista das encomendas (`CountryWar::queue`), sem
  campo novo no save.

**Medido com `share` = 0,5, `war` ligada, 1939, sem a regra → com a regra** (`tests/war_ai_orders.rs`):

| País | Aviões | Navios (mil t) | Depósito (bi) | Gasto militar/PIB |
|---|---|---|---|---|
| Reino Unido | 577 → 144.581 | 1.376 → 2.230 | 169 → 28 | 6,5% → 6,0% |
| EUA | 750 → 324.264 | 1.499 → 5.192 | 607 → 56 | 6,8% → 4,6% |
| França | 1.280 → 134.542 | 551 → 1.296 | 124 → 23 | 5,7% → 5,3% |
| Japão | 548 → 59.910 | 652 → 1.070 | 79 → 12 | 6,0% → 5,5% |
| Alemanha | 0 → 0 | 304 → 1.652 | 140 → 122 | 7,1% → 7,5% |
| URSS | 0 → 0 | 132 → 822 | 86 → 63 | 5,5% → 5,3% |

- **Leitura: a regra está certa, o dinheiro não.** O teto militar em paz dá 5 a 7% do PIB. O real
  (Eloranta, *Essays in Economic & Business History* XXXV, 2017, p. 122, tabela 2):

  | Gasto militar/PIB, % | 1925 | 1930 | 1935 | 1938 |
  |---|---|---|---|---|
  | Reino Unido | 2,5 | 2,3 | 2,8 | 6,5 |
  | EUA | 0,8 | 0,9 | 1,3 | 1,5 |
  | França | 2,5 | 4,6 | 6,0 | 6,8 |
  | Japão | 2,8 | 3,0 | 5,7 | 22,7 |

  - Hoje essa sobra vira depósito parado. Transformada em forças, faz frotas e aviações de dezenas
    a centenas de vezes as reais.
  - A RAF tinha 1.911 aviões de primeira linha em 3 set. 1939 (Richards, *Royal Air Force
    1939–1945*, vol. I, 1953, ap. V, p. 410); o jogo dá ao Reino Unido 144.581, 76 vezes mais.
  - A Luftwaffe tinha 2.916 aviões de combate em set. 1939 (Murray, *Strategy for Defeat*, 1983,
    tabela XXI, p. 101).
  - A Royal Navy tinha 12 couraçados e cruzadores de batalha efetivos e 6 porta-aviões (Roskill,
    *The War at Sea*, vol. I, 1954, p. 50).
  - Para a tonelagem da Marinha dos EUA em 1939 não achei página.
- É a dependência "o tamanho do orçamento militar" (acima): a regra sobe quando o teto for
  recalibrado.
- **Dois defeitos achados e consertados antes do PR, só no código novo.** A encomenda media a sobra
  de uma semana de janeiro, e o produto de dois valores em bilhões estourava o `Fixed`. O caminho
  que já roda no main (necessidades, modernização, composição, depósito) não tem nenhum dos dois;
  o hash do main não muda.

### A parcela pela razão de ameaça (FN17, chave `threat_orders`, desligada)

Decisão do dono em 2026-12-03 ("recomendadas"): a parcela de navios e aviões nas encomendas segue
a razão de ameaça da IA5, dentro do orçamento que a IA5 fixa.
- **A regra:** com `ai_budget`, cada janeiro a encomenda usa `threat_share` (no lugar de `share`)
  vezes a razão de ameaça. A razão é a sobra do ano sobre as necessidades dividida pelo dinheiro do
  teto de paz da IA5 (`peace_cap` do PIB), até 1. Com a IA5, essa sobra já é o teto vezes a
  ameaça (com o ritmo de meio ponto do PIB por ano). O resto da regra (mar e ar, a forma da força,
  os tetos dos tratados) não muda. O dinheiro sai da mesma sobra: o gasto militar sobre o PIB fica
  o da IA5.
- **`threat_share` = 100** (`data/military/peace.ron`, VALOR DE PROJETO). Com 500, o Reino Unido
  chegava a 11.731 aviões em 1939.
- **Medido** (`tests/threat_orders.rs`, `orders_by_the_threat_1925_to_1939`, ignorado, com `war,
  crisis,forces,ai_budget`, sem a chave → com ela), em 1939:

  | País | Aviões | Navios (mil t) | Gasto militar/PIB |
  |---|---|---|---|
  | Reino Unido | 577 → 2.813 | 1.376 → 1.376 | 1,49% → 1,39% |
  | França | 1.280 → 3.197 | 551 → 551 | 1,49% → 1,59% |
  | Japão | 548 → 2.146 | 652 → 654 | 1,92% → 1,72% |
  | Itália | 600 → 1.447 | 493 → 493 | 1,42% → 1,31% |
  | EUA | 750 → 798 | 1.503 → 1.503 | 0,30% → 0,30% |
  | Alemanha | 0 → 0 | 304 → 304 | 0,80% → 1,01% |
  | URSS | 0 → 0 | 132 → 132 | 2,05% → 2,22% |

  - A RAF tinha 1.911 aviões de primeira linha em 3/9/1939 (Richards, 1953, ap. V, p. 410): o
    jogo dá 1,5 vez isso.
- **Dependências anotadas:**
  - **Os navios quase não crescem:** o navio custa muito mais que o avião, e com a parcela de 100
    a parte do mar não paga um elemento inteiro na maior parte dos anos.
  - **A Alemanha e a URSS não têm aviação:** a encomenda segue a forma que a força tem, e as duas
    não têm aviões em 1925 (Versalhes; o dado da URSS). A Luftwaffe de 2.916 aviões de combate em
    1939 (Murray, 1983, tabela XXI, p. 101) precisa de uma regra para abrir um serviço novo.
  - **Os EUA ficam parados:** o gasto americano da IA5 fica em 0,3% do PIB, e a sobra é quase
    nula. É calibração da ameaça da IA5.
- **Na tela** (painel do país de cada IA, abaixo da meta militar; print 421): a parte da sobra do
  ano que vira navios e aviões em janeiro, a sobra sobre o PIB, o teto de paz e a razão de ameaça,
  com a conta da encomenda (`war::system`). O Reino Unido de março de 1926 encomenda 1,8 % da
  sobra (sobra de 1,80 % do PIB, razão 18 %). Sem a chave, nada muda.
- **Encomendar pela ameaça, para o jogador (IU2, decisão do dono em 2026-12-03):** a IA segue a
  regra; o jogador escolhe. `GameCommand::SetThreatOrders` liga ou desliga
  (`GameWorld::war_levers.threat_orders`, save 68 do IU1; desligado no começo). Ligado e com a
  chave, o governo do jogador encomenda em janeiro como a IA, pela mesma conta (`war::system`).
  Sem a chave, o comando fica guardado e não tem efeito. Medido
  (`tests/threat_orders.rs`, `the_player_orders_by_the_threat_when_it_asks`): o Reino Unido
  jogado tem 0 encomendas na fila em 15/1/1926 desligado e 4 ligado.
  - **Na tela** (Governo → Forças → "Encomendas", "Encomendar pela ameaça"; atalho H; print 422):
    ligado ou desligado. A linha diz a parte da sobra que vai (ou iria) a navios e aviões, a sobra
    sobre o PIB, a razão de ameaça e o teto de paz. O Reino Unido de março de 1926 iria encomendar
    2,8 % da sobra (sobra de 2,80 % do PIB, razão 28,4 %). Mobilizado, ninguém encomenda pela
    ameaça.

**Dependências, com dono, para a calibração:**
1. **Versalhes, no dado:** só tem o teto do exército (100 mil homens). Os navios por contagem
   (art. 181) e a proibição de aviação e submarinos (arts. 191 e 198) estão só na nota da
   cláusula; a Alemanha chegou a 1.148 mil t de navios capitais. É do thread dos tratados.
2. **Couraçados britânicos em 1925:** o dado de forças dá 22 couraçados a 30 mil t, 660 mil t.
   O tratado manteve 22 navios capitais britânicos com 580.450 t (Five-Power Treaty, cap. II,
   parte 1, em *FRUS 1922*, vol. I, doc. 77, p. 254).
   - O teto de 525 mil t (art. IV, p. 250) é o da tonelagem de substituição. Lido como teto do
     total, ele dá o que o tratado deu: nenhum navio capital novo do Reino Unido até 1936.
   - A tonelagem por navio do dado (30 mil t, contra ~26,4 mil t em média) fica para o dado de
     forças conferir.
3. **URSS sem aviação em 1925 no dado:** ela tinha força aérea.
   - A Administração da Frota Aérea Vermelha é de maio de 1918, e em 1924 "one hundred combat
     aircraft were built and delivered to the air force" (Yakovlev, *Fifty Years of Soviet
     Aircraft Construction*, 1970; o scan não traz número de página).
   - O total de 1925 ficou sem página.
   - Com a regra mantendo a forma, a URSS nunca cria uma aviação. É do dado de forças.
   - A Alemanha em zero está certa, por Versalhes.

As três mudam o jogo de hoje, porque `forces` está ligada no main: ficam para a calibração.

**O motor da fase 6** (a opção (c), não feita): a IA repõe o que envelhece, por vida útil de cada
tipo, e só cresce por ameaça. Os anos de 1925 a 1935 foram de frotas estáveis sob os tratados. Pede
a idade das formações, que é campo novo no save.

## Crise e declaração (fatia B, desenho)

A guerra nasce de uma exigência recusada; não há declaração seca. A fatia B põe no estado a crise
e a guerra declarada, sem combate (o combate é a fatia C, e até lá a guerra só mobiliza, compra e
pesa no orçamento).

**Estado** (no fim de `WarState`, então o save anterior lê pelo mesmo degrau de bytes vazios):
- `Crisis`: quem exige, de quem, a exigência como cláusulas do catálogo de tratados (`treaty.rs`,
  as mesmas que a paz da fatia D executa por `treaty_exec`), prazo em semanas, degrau atual e
  quem já tomou lado;
- `War`: os dois lados (líder e quem entrou), data de início, a crise de origem e a exigência em
  jogo.

**Degraus.** Exigência → prazo correndo → resposta: aceitar (as cláusulas executam como tratado e
a crise fecha), recusar, ou deixar vencer, que conta como recusa → quem exigiu decide: declarar
guerra ou recuar (a crise fecha sem nada). Declarada a guerra, entra quem as cláusulas obrigam (abaixo,
"Terceiros"), e cada um decide na semana seguinte.

**IA mínima: só responde.** Ela nunca exige nem declara.
- Como alvo, pesa a força contra o que se pede (W3, dono, 2026-11-17). Força é o **poder de
  combate** em terra de quem exige sobre o seu (`crisis::force_ratio`): o fogo do equipamento das
  formações de terra (os homens, o equipamento e a sua geração) vezes o treino médio, como a
  frente lê. Até 2026-11-24 era o número de homens, e um exército grande e mal armado fazia ceder
  um menor e moderno (a sombra da IA mostrou a China fazendo o Japão ceder a Manchúria). Pelo mar
  (sem fronteira terrestre entre os dois), a força de quem exige conta pela sua parte das duas
  marinhas em tonelagem vezes `sea_full` (2.000 por mil, **valor de desenho**), no máximo inteira.
  **Dependência:** as forças de 1925 entram todas plenamente equipadas e treinadas, na mesma
  geração, então em 1925 o poder de combate ainda sai quase igual aos homens (China e Japão: 6.867
  por mil, com fronteira terrestre pela Coreia e por Kwantung). O equipamento e o treino de 1925
  por país, com fonte, são dado da calibração. O que se pede é o peso
  das cláusulas exigidas sobre o total do país, medido pela avaliação de proposta dos tratados
  (população, PIB e território que a exigência leva, e se leva a capital). A razão exigida para
  ceder sobe com essa parcela, numa curva em dados. Uma exigência periférica cede a partir de 3×
  (valor de desenho). Uma exigência existencial (anexação total, fim do Estado, a capital, a
  maior parte da gente ou do território) nunca cede, qualquer que seja a razão. Casos:
  - Crimeia, 2014: parcela pequena e periférica diante de força muito maior, cedida sem guerra;
  - Israel, 1948: parcela existencial, recusada diante de força maior.
  Os dois viram testes de jogo: `a_peripheral_demand_by_a_threefold_force_is_yielded` e
  `an_annexation_is_refused_whatever_the_odds`.
- Quem exigiu e ouviu recusa recua.
- Cada termo aparece na tela da crise.

**Exigência sem motivo** (W1): permitida. Fica registrada como exigência sem casus belli, para a
reputação e para o canal de ameaça do thread de blocos (dormente hoje).

### A paz segura o par (3, chave `crisis_after_peace`, desligada)

**O defeito medido** (`docs/calibration-war.pt-BR.md`; rodada de 2026-12-05, perfil cheio + I1 +
`construction_loop_fix`):
- O IA13 deixa cada par exigir num mês fixo do ciclo de `cooldown_months`:
  `(a·31 + b·17) mod 60 == (ano·12 + mês) mod 60`. Para China (59) e Japão (60), dá maio dos anos
  terminados em 2 e 7.
- A crise abre em 2 de maio, a recusa vence com o prazo de 4 semanas e a guerra começa em 1º de
  junho.
- A paz não deixava rastro na decisão, e a mesma guerra voltava a cada 5 anos: 16 crises e 14
  guerras entre China e Japão, de 1937 a 2022.

**A regra:**
- Com a chave, um par preso por um tratado assinado na mesa, em lados opostos, não abre crise.
  - Vale enquanto o tratado está em vigor e por mais `cooldown_months` (60) depois que ele acaba.
  - O tratado é a paz da última guerra entre os dois, ou outro tratado entre eles: a chave
    `agreement-…` dos acordos fechados na mesa.
  - Os tratados de 1925 não contam.
- O mês do ciclo continua a espalhar os pares na primeira exigência.

**`claim_held` (item 5 da guerra) já cobre o caso da China.** Essa chave existente fica fora do
perfil cheio. Com ela, a reivindicação só move uma exigência enquanto o alvo tem o estado. A
China já tem Kwantung desde a crise de 1937, cedida sem guerra, e por isso não exige mais. A
chave 3 cobre o que `claim_held` não vê: a reparação (FN10), a cessão parcial e o par que volta a
brigar depois de uma paz.

**A rodada** (`main` `e2327865`, data hash `fe70a40c74ce129d`; perfil cheio + I1 +
`construction_loop_fix`; 101 anos; a coluna sem chave vem da rodada do #609):

| | Sem chave | + `claim_held` | + `crisis_after_peace` |
|---|---|---|---|
| Crises CHN→JAP | 16 (1937-05-02 e todo maio de ano em 2 e 7, de 1947 a 2022) | 1 (1937-05-02) | 2 (1937-05-02, 1947-05-02) |
| Guerras CHN×JAP | 14 (1º de junho, de 1947 a 2022) | 0 | 1 (1947-06-01) |
| Crises / guerras no mundo | 23 / 20 | 7 / 4 | 6 / 8 |
| Hash final | `5aa148ec…` | `18b3dfae…` | `fd94f950…` |

Com `crisis_after_peace`:
- A guerra da Polônia contra a Alemanha de 1929 também some. O par tem um tratado da mesa, e a
  regra conta qualquer tratado, não só a paz.
- Aparecem a guerra civil e a guerra colonial da China contra a CSR, em 1992 e 1994.

### Terceiros: quem entra, por qual cláusula (W4)

Decidido pelo dono em 2026-11-17: o aliado entra somente quando as cláusulas preveem o caso, e
aliança é mais do que defesa mútua. O vocabulário é o da literatura. **Aliança** é o gênero: um
acordo formal com alguma obrigação militar. As espécies são as do Correlates of War (Gibler 2009,
Formal Alliances v4.1):
- tipo I, **pacto de defesa**: ajudar com força se o outro for atacado;
- tipo IIa, **pacto de neutralidade**: não ajudar quem ataca o outro;
- tipo IIb, **pacto de não agressão**: não atacar o outro;
- tipo III, **entente**: consultar na crise.

As cláusulas são as obrigações do ATOP (Leeds e outros 2002, v5.1), cada uma com sua condição:
- **defesa**: entrar se o parceiro for atacado;
- **ofensiva**: entrar também na guerra que o parceiro começa;
- **neutralidade**: não ajudar quem ataca o parceiro (não entrar contra ele);
- **não agressão**: não atacar o parceiro;
- **consulta**: ser ouvido na crise.

Um tratado é um feixe dessas cláusulas, que pode ser unilateral: a garantia britânica à Polônia,
de 1939, é uma cláusula de defesa num sentido só. O tipo do tratado sai do feixe pela regra do
COW, e o thread de blocos rotula o bloco militar pelo mesmo feixe. Em `clauses.ron` (do thread
dos tratados) são `defence`, `offence`, `neutrality`, `non_aggression` e `consultation`.

Na declaração, para cada terceiro, a regra lê o feixe que ele tem com cada lado:
- tem **defesa** com o lado atacado (o que recebeu a declaração): está obrigado a entrar;
- tem **ofensiva** com o lado que declarou: está obrigado a entrar;
- tem **neutralidade** com um lado: não pode entrar contra ele;
- a **consulta** dá aviso na crise, sem obrigação de entrar.

A tela da crise mostra, antes de declarar, quem entraria e por qual cláusula.

**No tick (W4, com `treaties_in_force`, `forces` e `crisis` ligadas).** Na declaração,
`war::third::on_declaration` lê `TreatyState::duties(quem declarou, quem recebeu)` (contrato do
#181, por sigla):
- **defesa ou garantia de fronteira** chama o terceiro para o lado atacado; **ofensiva** com as
  partes nomeadas chama para o lado de quem declarou. Chamado para os dois lados, o terceiro
  atende só à defesa: a defesa vem antes da ofensiva;
- **neutralidade** com um lado impede de entrar contra ele (a chamada nem é feita);
- **não agressão** do próprio agressor é quebrada no ato: `record_breach(..., Attacked { war })`;
- a cláusula **suspensa** (o parceiro quebrou o acordo antes, `suspended`) não chama nem custa;
- a **IA** chamada entra na hora e chama a reserva (a escolha dela é da fase 6);
- o **jogador** recebe uma chamada (`Conflicts::calls`) com `call_weeks` semanas (2) para
  `AnswerCall { honour }`. Honrar entra na guerra; não honrar grava a quebra
  (`record_breach(..., CallUnanswered { war })`), cujo valor é o custo de um ano das forças dele
  aos preços da semana: a ajuda que ele deixou de dar. O prazo vencido honra
  (P2, decidido pelo dono; `lapsed_call_honours` em `crisis.ron`).

A tela lê `war::third::who_would_join(world, quem declara, quem recebe)`, a mesma conta, linha a
linha: quem, por qual acordo e cláusula, de que lado, e se está suspenso ou barrado.

O motivo da crise (`Crisis::casus_belli`) passou a ser a causa registrada pelos tratados contra o
alvo (`TreatyState::cause`), a do registro de quebras.

| Caso | Como foi | Como o jogo lê | Teste |
|---|---|---|---|
| Itália, 1914 | A Tríplice Aliança (1882) era defensiva. A Itália declarou neutralidade e tratou a Áustria-Hungria como agressora: não houve *casus foederis* | só defesa com a Áustria, e a Áustria declarou: a Itália não é obrigada | `a_defence_pact_does_not_bind_when_the_ally_attacks` |
| Pacto de Aço, 1939 | o art. III obriga a ficar ao lado do parceiro em qualquer "complicação militar", sem perguntar quem começou | ofensiva mais defesa: a Itália é obrigada quando a Alemanha declara | `the_pact_of_steel_binds_in_any_war` |

### Honrar ou trair (dono, 2026-11-17)

Quebrar o tratado é possível, e o preço é muito alto. Quando a cláusula chama o país, o jogador
recebe uma entrada no diário com prazo e duas saídas, honrar ou não honrar. É uma decisão rara, com
dois passos e ponto de restauração. Na fatia B, a IA honra sempre. A escolha da IA é da fase 6 e vai
pesar os mesmos termos do preço, mais a força relativa e o estado de preparo (Itália em 1939).

#### O preço de trair: desenho para o dono

Não honrar é uma **quebra da cláusula de defesa** na regra que os tratados já têm
(`treaties.pt-BR.md`, seção 9). A guerra não cria um sistema de punição próprio: ela chama a regra
de quebra com o valor da cláusula. O que entra:

| Peça | O que faz | De onde vem | Medida |
|---|---|---|---|
| Registro | data, cláusula, guerra que a chamou | tratados, 9.1 | — |
| Suspensão recíproca | o traído pode suspender o que dava em troca (sua defesa, base, acesso) sem quebrar | tratados, 9.2 (Viena, art. 60) | as cláusulas do mesmo acordo |
| Causa | o traído ganha causa contra quem traiu | tratados, 9.3 | o valor da cláusula: a força que ele deixou de receber sobre a ameaça (termo "Segurança") |
| Reputação | sobe pelo valor da quebra e cai 10 % ao ano; desconta as promessas de quem traiu em toda mesa futura | tratados, 9.4 e termo "Confiança" | o mesmo valor |
| Boa vontade | perda com o traído e, pela metade, com cada país que tem defesa com o traído | influência, canal "Cumprimento" | o mesmo valor, meia-vida de 8 anos |
| Legitimidade em casa | cada grupo de interesse soma ou tira conforme a sua posição sobre a guerra | política | peso do grupo × posição |

**Atenuante sem regra nova.** Se o parceiro quebrou antes uma cláusula do mesmo acordo (a
consulta, na Itália de 1939), a defesa já está suspensa pela 9.2: não honrar não é quebra e não
custa reputação. Fica só a boa vontade com o parceiro, que perde pela metade.

**Fora do caso não é traição.** Se a cláusula não cobre a guerra (só defesa, e o parceiro atacou:
Itália, 1914), não há chamada nem preço.

**Recomendação: reputação de segurança separada da de dinheiro.** Hoje os tratados têm uma
reputação por país, e a dívida tem a sua (`default_history`). Recomendo que a quebra de cláusula
militar (defesa, ofensiva, neutralidade, não agressão) suba uma **reputação de segurança** própria,
lida pela mesa só quando a proposta tem cláusula militar. A quebra de pagamento, tarifa ou capital
fica na reputação geral. Dois motivos:
- é o que a literatura mede: Gibler (2008) acha que o Estado que abandona aliado forma menos
  alianças depois; Tomz (2007) acha a reputação do devedor ligada ao pagamento, não às alianças;
- no jogo, a França de 1938 não deve pagar juros mais altos por Munique, mas deve achar menos
  quem prometa defendê-la.

**Alternativa: uma reputação só**, como os tratados já desenham. É mais simples (um número, um
termo na mesa), mas mistura a dívida com a guerra, e o país que trai um aliado passa a pagar mais
pelo crédito.

**Combinado com o thread dos tratados (2026-11-18).**
- `Reputation { general, security }` por país, as duas subindo pelo valor da quebra e caindo 10 %
  ao ano (`Weights::reputation_decay`).
- Sobem `security`: `defence`, `non_aggression`, `consultation`, `border_guarantee`,
  `troops_quota`, e as duas cláusulas novas, `offence` e `neutrality`. As outras cláusulas sobem
  `general`, e a dívida segue em `default_history`.
- Na mesa, o termo "Confiança" de cada cláusula lê a reputação da sua espécie: uma proposta mista
  desconta cada cláusula pela sua, e não a proposta inteira por uma só.
- A guerra grava a quebra por `TreatyState::record_breach(agreement, clause, by, value, date,
  BreachCause::CallUnanswered { war })`, que faz 9.1, 9.3 e 9.4. Antes ela pergunta
  `TreatyState::suspended(agreement, clause, by)`: se der verdadeiro, a defesa já estava suspensa
  e não há quebra.
- A boa vontade fica com a guerra, pela influência.
- O contrato entra na fatia dos tratados depois do #158. A fatia B desenha contra essa
  assinatura e a chama quando ela estiver no main.

**Decidido pelo dono (P1–P3, 2026-11-18), com as recomendações:**
1. **P1, reputação:** duas, `security` e `general`. A reputação é dos tratados; a guerra só grava
   a quebra.
2. **P2, prazo da chamada vencido:** conta como honrar. "Trair é decisão, honrar é o natural":
   não honrar é um comando explícito do jogador na entrada da chamada, decisão rara com
   confirmação em dois passos e ponto de restauração; sem resposta, o país entra na guerra.
3. **P3, troca de regime:** corta a reputação de segurança pela metade (tratados).

**Medida de controle.** Na literatura, as alianças são honradas em cerca de 75 % dos casos em que
a cláusula as chama (Leeds, Long e Mitchell, 2000). Quando a IA decidir (fase 6), a taxa de
honrar nas rodadas longas deve ficar perto disso; até lá a IA honra sempre.

| Caso | O que houve | O custo, pelas fontes | Para o jogo |
|---|---|---|---|
| Itália, 1914 | neutralidade apesar da Tríplice, e em 1915 guerra do outro lado (Tratado de Londres) | pouco imediato, porque o texto a cobria; a fama de parceiro incerto ficou | não é traição: a cláusula não cobria o caso |
| Itália, 1939 | não beligerância apesar do Pacto de Aço; Roma alegou a quebra alemã da consulta e o despreparo; entrou em junho de 1940 | o pacto sobreviveu; a Itália perdeu peso junto à Alemanha | traição atenuada quando o outro quebrou a consulta antes |
| França, 1938 | Munique: a França não honrou o tratado com a Tchecoslováquia | Moscou concluiu que não podia contar com o Ocidente, o que preparou o pacto de 1939; os pequenos aliados viram que o tratado não protegia | o caso de referência do preço: reputação e valor dos pactos dos outros |

Fontes:
- Gibler, D. (2008). The Costs of Reneging: Reputation and Alliance Formation. *Journal of Conflict
  Resolution* 52(3).
- Tomz, M. (2007). *Reputation and International Cooperation: Sovereign Debt across Three
  Centuries*. Princeton.
- Leeds, B. A., Long, A. G. e Mitchell, S. M. (2000). Reevaluating Alliance Reliability. *Journal
  of Conflict Resolution* 44(5).
- [COW Formal Alliances v4.1](https://correlatesofwar.org/data-sets/formal-alliances)
- [ATOP, via QoG](https://datafinder.qog.gu.se/dataset/atop)
- [Tríplice Aliança](https://en.wikipedia.org/wiki/Triple_Alliance_(1882))
- [1914-1918 Online, Itália](https://encyclopedia.1914-1918-online.net/article/london_treaty_of_1915)
- [Pacto de Aço](https://en.wikipedia.org/wiki/Pact_of_Steel)
- [Munique](https://en.wikipedia.com/wiki/Munich_Pact)

O valor de cada termo vem da regra de quebra dos tratados; a guerra só fornece o valor da cláusula.

**Telas.** Exigir e declarar são decisões raras em Agendas, com confirmação em dois passos e
ponto de restauração (`Reason::War`) antes de cada uma. A crise vira uma entrada do diário com:
- o prazo em barra;
- a exigência e a parcela do país que ela leva;
- a resposta esperada da IA, com seus termos;
- quem entraria e por qual cláusula.
Quem recebe a exigência tem "aceitar" e "recusar" na mesma entrada. Quem é chamado por cláusula
tem "honrar" e "não honrar", com o preço à vista.

**Decisões do dono (2026-11-17):**
- W1: exigência sem motivo é permitida, com registro;
- W2: prazo padrão de 4 semanas, em dados;
- W3: a força pesa contra a parcela pedida; o existencial nunca cede;
- W4: entra quem a cláusula obriga; trair é possível e caro.

## A guerra no tick (fatia C, desenho)

A fatia C põe no tick a guerra declarada pela crise (fatia B) e a guerra colonial que nasce da
revolta (decisão I3 do dono, opção A). Só terra nesta fatia: o termo "ar" do combate em terra fica
neutro, e mar e ar entram na fatia C2. Chave `war` em `data/rules.ron`, desligada; precisa de
`forces`. Sem guerra declarada, nada muda e o hash é o da `main`.

### Estado

Guardado e no hash só quando há guerra:
- **controle por estado:** quem ocupa cada estado. A ocupação muda o controle, não o dono; o dono
  muda só pela paz (`treaty_exec`);
- **por frente:** objetivo (um estado inimigo ou nenhum) e postura (atacar, manter, recuar),
  dados pelo jogador ou pela IA;
- **por segmento:** avanço acumulado em km;
- **por guerra:** a conta (`WarLedger`) e a exaustão de cada lado;
- a data do último registro de revolta lido (guerra colonial, abaixo).

A frente e o segmento não são estado: saem toda semana da vizinhança dos estados, pelo controle.

### Passo semanal

No sistema das forças, depois do passo de paz, para cada guerra:
1. **frentes:** toda fronteira contínua de terra entre estados controlados por lados opostos;
   cada par de estados vizinhos é um segmento;
2. **repartição:** os elementos de terra de cada país vão às frentes pelo peso de cada frente, e
   dentro da frente aos segmentos por `allocate` (regra aberta, decisão 1);
3. **combate:** `land_step` por segmento, com o terreno de `state_terrain`, o suprimento de
   `supply` desde o depósito e a fortificação do defensor; a decomposição fica para a tela;
4. **perdas:** os elementos perdidos saem das formações; os mortos e os inválidos saem da
   pirâmide, na faixa de serviço (decisão 7); o equipamento perdido volta como reposição;
5. **avanço:** o avanço de cada segmento soma; passada a profundidade do estado (raio da área),
   o controle muda para o atacante e a frente se refaz na semana seguinte;
6. **ocupação:** o ocupado paga ao ocupante, com guarnição e devastação (G3, abaixo);
7. **conta, exaustão e apoio:** `WarLedger` soma gente, bens, dinheiro, produção perdida e preços;
   `exhaustion` dá a exaustão material; o apoio à guerra (G4) decide a paz.

### Fim

Quem decide a paz e a rendição é o **apoio à guerra** (G4, abaixo), não a exaustão.
- **Paz negociada:** o lado cujo apoio cai abaixo do limiar de paz oferece parte da exigência da
  crise; o outro aceita quando o que ainda pode tomar vale menos que a oferta. O jogador propõe e
  responde em Agendas.
- **Rendição:** com o apoio no fundo, o lado aceita a exigência inteira.
- Nos dois casos a paz é um `treaty::Proposal` executado pela mesa de tratados (`settle`, `queue`),
  e o acordo fica em `agreements` com as cláusulas contínuas (ocupação, limite de armas), testadas
  todo mês. A guerra termina com o acordo gravado.
- **A exaustão material fica** como insumo do apoio (privação, gasto) e como limite físico: sem
  homens, munição ou combustível, a frente não ataca, por mais apoio que haja.
- **Terceiros no meio da guerra:** quando um país entra ou é atacado durante a guerra, as chamadas
  dos acordos dele seguem a regra W4 (P2: sem resposta, entra; não honrar é comando explícito).

#### A primeira paz espera (2a, chave `peace_ask_wait`, desligada)

**O defeito medido** (`docs/calibration-war.pt-BR.md`; rodada de 2026-12-05, perfil cheio + I1 +
`construction_loop_fix`):
- As 20 guerras da rodada duraram de 7 a 21 dias.
- A IA só declara com poder alcançável de pelo menos `war_ratio` (2000). Assim, o lado declarado
  já nasce perto de 1/3 do poder de combate inimigo, o `peace_ratio` (333) da IA14, ou abaixo
  dele.
- O contador `asked` de cada país começava em `ask_weeks`, como se já tivesse esperado. O
  declarado pedia a paz na primeira semana, e a IA que declarou aceitava a própria vitória (NEG1).
- No traço semana a semana:
  - China contra Japão (1947): `ratio_b` 106 e paz em 7 dias;
  - Polônia contra Alemanha (1929): 344, 343 e 235, e paz no 21º dia;
  - o apoio do declarado ficou em 757 a 811, longe do `peace` (300).

**A regra:** com a chave, quem entra numa guerra começa o contador em zero. O primeiro pedido de
paz espera as mesmas `ask_weeks` (8) que separam dois pedidos, e a frente decide antes da mesa.
- O governo que cai continua a pedir na hora (`fallen`), como antes.
- A IA que declarou continua livre para desistir a qualquer semana.

**A rodada** (`main` `cae6cabd`, data hash `d4f3de01b7ffa7b7`; perfil cheio + I1 +
`construction_loop_fix`; 101 anos; chave desligada medida na rodada do #609, com a mesma hash
final `5aa148ec…`):

| | Desligada | Ligada |
|---|---|---|
| Guerras terminadas | 20 | 15 |
| Duração (mín. / mediana / máx.) | 7 / 10 / 21 dias | 7 / 58 / 1 617 dias |
| China contra Japão | 14 guerras de 7 a 13 dias, a cada 5 anos | uma, de 1947-06-02 a 1949-10-11 (862 dias), sem outra depois |
| Guerra civil e colonial (China contra CSR) | nenhuma | três, de 1998 a 2007: 98, 287 e 1 617 dias |
| Teste nuclear | nenhum | Japão 1999-01-12, China 2004-01-13 |
| Baixas em terra acumuladas em 2026 | GER 5 534, POL 12 097 | GER 10 013, POL 20 985, CHN 67 301 765, CSR 4 442 434 |

**O que a guerra longa destapa, sem conserto aqui:**
- As baixas da China (67 milhões, contando mortos, feridos e prisioneiros) vêm da guerra contra a
  CSR, de 1999 a 2005. A guerra contra o Japão, através do mar, não deixa baixas em terra.
- Os soldados da China passam de 2,3 milhões (1948) a 6,2 milhões (1950), 11,7 milhões (1975) e 45
  milhões (2025). Desligada, a China fica com 1,1 milhão em 2025.
- Ficam como achados para a etapa de "ligar as regras juntas" e a calibração.

### Guerra colonial (I3, opção A; G6)

Combinado com o thread das fronteiras (seção 11 de `borders.pt-BR.md`, "A revolta e a guerra"):
a revolta é uma **proclamação seguida de guerra**, como a da Indonésia de 1945 a 1949. Está
atrás de `war`. Com `war` desligada, a revolta segue como antes, uma separação sem acordo, e o
hash não muda. O código está em `crates/bf-sim/src/war/colonial.rs`, os números em `colonial`
de `data/military/war.ron`.

**Partição na revolta.** A independência continua decidindo a revolta com a regra do thread de
fronteiras: recusa e a mobilização passando a marca. O que muda é o `release(How::Revolt)`: ele
passa ao `Secede` só os estados que a guarnição não segura.
- A guarnição são os soldados da metrópole nas regiões da unidade (`war.soldiers`).
- Cada estado custa 2 homens por mil habitantes, o mínimo de O3 para população calma (Quinlivan,
  1995). O dono fica primeiro com os estados com porto e depois com os mais populosos, enquanto a
  guarnição pagar.
- **O primeiro porto fica sempre com a metrópole,** mesmo sem guarnição que pague: é o mais
  populoso, onde estão a administração e a frota (`first_port`). Sem ele, a Malásia de 1925
  proclamava inteira, e o Reino Unido não tinha por onde desembarcar. A tela da recusa avisa: "você
  mantém ao menos o porto de X".
- O movimento leva sempre ao menos um estado: o último nessa ordem.
- Na Argélia de 1925, a guarnição segura Argel, Constantina e Orã, e o Saara (`DZA-SUD`) proclama.
  A granularidade por estado é grossa: a guerrilha que nasce no interior de um estado segurado
  pela costa (o Aurès, em Constantina) depende da fatia seguinte, a guerrilha por guarnição
  faltante.

**Gatilho.** Toda segunda-feira o sistema de forças lê os `Record` de revolta dos sete dias
anteriores e abre a guerra pelo `open_war`, extraído de `crisis_decide`.
- Lado A é a metrópole, com a exigência `Union`. Lado B é o país novo.
- A abertura não chama terceiros pelos acordos. Eles só leem a guerra; a entrada deles fica para
  a fase 6.
- A guerra fica registrada em `WarState::colonial`: a unidade, os estados mantidos, os homens
  desembarcados e se a metrópole chega por terra. Save 34.
- O `Record` da independência não mudou de formato.

**Teto da expedição.** Nos segmentos contra a colônia, a metrópole luta só com a guarnição que
ainda tem na unidade mais os homens desembarcados. O resto do exército fica nas outras frentes.
- A cada semana desembarcam `men_per_port_week` (1.000) homens por porto que ela segura e
  controla na unidade, até `expedition_cap` (500‰) dos seus homens de terra.
- Fonte (Horne, 1977): na Argélia, cerca de 80 mil homens em novembro de 1954 e cerca de
  400 mil em 1956–57, por Argel, Orã e Bône. São 320 mil em dois anos, uns 3.000 por semana, cerca
  de 1.000 por porto.
- 500‰ é a metade do exército. Os 400 mil da Argélia exigiram a convocação dos reservistas e o
  serviço de 27 meses (1956). No jogo, a França de 1925 já mobilizada tem 742 mil homens de terra,
  e o teto fica em 371 mil, abaixo dos 400 mil. A diferença é **mobilização que falta** (a lei de
  serviço em guerra, o prazo de serviço maior), não um teto a inflar.
- Colônia alcançável por terra (busca sobre `neighbours` a partir da metrópole) não tem teto.
- Sem porto, não chega reforço.
- **Quanto mandar.**
  - A IA da metrópole dosa: manda até cobrir 20 por mil da população que segura na unidade (O3,
    população hostil; `cover_target` 1000), nunca acima do teto.
  - O jogador decide com `GameCommand::SetExpedition`, na janela "Guerra", seção "Expedição a X".
    Ele dá a ordem em passos de 10 mil ou volta à regra.
  - Os homens desembarcam, ou voltam, pelos portos, no ritmo de cada semana.
  - Sem a dosagem, a IA desembarcava sem critério até o teto: o Reino Unido punha 217 mil na
    Malásia.

**Irregulares.** O país novo luta com a unidade `irregular`.
- Combatentes = apoio à guerra do país × `armed_share` (20‰) × homens em idade de serviço de
  **toda a unidade**, inclusive dos estados que a metrópole segura: o movimento recruta lá também.
- **Mobilização e apoio são grandezas diferentes.**
  - A mobilização é a parte do povo que apoia o movimento antes da proclamação. É ela que decide
    se há exigência e revolta (independência).
  - Depois da proclamação, o movimento é um Estado em guerra. A parte que luta e recruta passa a
    ser o apoio à guerra dele (G4), que cai com as baixas e com a duração como o de qualquer país.
    Por isso o apoio substitui a mobilização no alvo de combatentes.
  - A marca da revolta (200‰) dava 8 mil na Argélia, abaixo da fonte. O apoio, que começa em 800,
    dá o número da fonte.
- Começam com `initial_share` (100‰) dos combatentes e metade das armas (GC3).
- A cada semana recrutam `recruit_week` (25‰) da distância até os combatentes, freados pela
  parte armada: sem armas, os recrutas esperam. As armas chegam pelas compras e pelo depósito da
  fatia A2, ou seja, pelo orçamento.
- Por GC1, as formações coloniais da metrópole passam para o país novo na proporção da
  população colonial que a unidade tem vezes a mobilização.

| Conferência (absoluta) | Jogo | Fonte |
|---|---|---|
| Argélia, combatentes com apoio 800 | 21.198 com a gente de 1925; ×1,6 até 1954 dá cerca de 34 mil | ALN, 15 a 40 mil (NWC, DTIC ADA422710) |
| Malásia, idem | 13.403 com a gente de 1925 | MNLA, 5 a 10 mil, pico de 7 a 8 mil (IWM) |

A Malásia passa porque o jogo não separa a base étnica. O MNLA recrutava quase só na comunidade
chinesa, cerca de 38%. Com essa parte, ficaria por volta de 5 mil. Fica anotado para a
calibração; não é meta.

**Guerrilha.** Perder a frente não extingue o movimento. Nos estados da unidade que a metrópole
segura ou controla, toda semana:
- Os armados dali, isto é, os armados vezes a parte da população da unidade que vive lá,
  emboscam. A metrópole perde `ambush` (5‰) deles por semana em baixas.
- Os irregulares perdem as baixas da metrópole vezes a razão de troca, que é 2 + 1,6 × a
  cobertura.
  - Cobertura: os homens da metrópole na unidade sobre 20 por mil da população que ela segura lá
    (O3, população hostil).
  - A reta passa pelos dois casos: Malásia, troca ≈ 3,6 com cobertura ≈ 1; Argélia, troca ≈ 5,5
    com cobertura ≈ 2,2.
- A taxa de emboscada é um valor de desenho entre a Argélia (≈ 10‰) e a Malásia (≈ 2‰). A
  dispersão é de seis vezes, e fica anotada.
- As baixas entram nas perdas que o apoio lê (G4) e são enterradas.
- A guarnição e os desembarcados ficam **amarrados** na unidade (`Colonial::tied`), e a série
  mostra quanto do exército isso é.
- Enquanto tiver armados, o país novo não é "overrun", e o território perdido não pesa no apoio
  dele: a guerrilha não se mede por terra segurada.

**Apoio.** A metrópole começa em `support.colonial` (550), o valor do arquivo que até agora não
era lido. O país novo começa em 800 (GC2, o mesmo de um país atacado). O resto do apoio segue a
regra G4.

**Fins.** São dois, e cada um tem o seu teste em `tests/war_colonial.rs`:
- **A metrópole desiste** (apoio < 300, o caminho `withdrawn`). Os estados que ela ainda tem na
  unidade passam ao país novo por `Transfer`, sem deixar enclave, e ela reconhece o país novo.
- **A colônia perde** quando o apoio dela cai abaixo de 300 **ou** quando os armados chegam a
  zero. Ela não é mais tomada por território. A `Union` sai pela ponte dos tratados (`treaty_exec`), sem
  passar pela mesa. A IA da metrópole avaliava a união do Saara como negativa e recusava a paz
  pela qual lutava.
  - Se a metrópole é do jogador, a proposta vai à mesa como numa guerra comum e precisa de
    `negotiation`.
  - Uma semana depois, as regiões da unidade voltam a ser colônia. O movimento recomeça em
    `movement_after_reconquest` (500‰) da marca da revolta, ou seja, 100‰ (GC5, em dado).
- Nos dois testes, no dia em que a fronteira muda, a população e o dinheiro do mundo fecham
  iguais e nenhuma região fica sem dono vivo.

**Conferências até o fim (G6), série por ano.** A revolta é posta à mão em fevereiro de 1925
(`war_colonial.rs`, testes `#[ignore]`, rodados no slot). A IA dosa a expedição à cobertura O3.
As colunas são: apoio dos dois lados, regiões controladas (metrópole/país novo), armados,
desembarcados, homens amarrados (e a parcela do exército, em ‰) e baixas acumuladas.

*Argélia (FRA × DZA)*:
- Sem G8, a França desiste em set/1929, depois de 4,6 anos: perto da faixa de 5 a 8 anos.
- **Com G8 (fator 3), desiste em jan/1931, depois de 5,9 anos: dentro da faixa.**

| data | apoio FRA/DZA | regiões | armados | desembarcados | amarrados (‰) | baixas FRA/DZA |
|---|---|---|---|---|---|---|
| 1926-02 | 587 / 492 | 4/0 | 7.455 | 135.222 | 143.616 (193) | 2.547 / 7.248 |
| 1927-02 | 458 / 516 | 4/0 | 4.220 | 137.312 | 145.724 (196) | 4.102 / 12.821 |
| 1928-02 | 405 / 476 | 4/0 | 5.664 | 139.447 | 147.875 (199) | 5.426 / 17.564 |
| 1929-02 | 362 / 439 | 4/0 | 5.689 | 141.620 | 150.064 (202) | 6.939 / 22.988 |
| 1930-02 | 328 / 401 | 4/0 | 5.494 | 143.836 | 152.297 (205) | 8.382 / 28.156 |
| 1931-01 | desiste | 0/4 | 4.777 | — | — | 9.570 / 32.417 |

*Malásia (GBR × MYS)*, com o porto mantido em MYS-FMS:
- Sem G8, o Reino Unido desiste em nov/1929 (4,8 anos); com G8 (fator 3), em out/1930
  (5,7 anos).
- **O critério de mais de 10 anos não passa:** fica como dependência anotada, não como meta.

| data | apoio GBR/MYS | regiões | armados | desembarcados | amarrados (‰) | baixas GBR/MYS |
|---|---|---|---|---|---|---|
| 1926-02 | 562 / 570 | 5/0 | 5.655 | 53.000 | 53.073 (121) | 1.178 / 3.244 |
| 1927-02 | 463 / 535 | 5/0 | 5.562 | 93.849 | 93.922 (215) | 2.666 / 8.186 |
| 1928-02 | 411 / 493 | 5/0 | 5.175 | 95.661 | 95.735 (219) | 4.054 / 13.161 |
| 1929-02 | 359 / 457 | 5/0 | 4.864 | 97.565 | 97.639 (224) | 5.352 / 17.824 |
| 1930-02 | 321 / 421 | 5/0 | 4.582 | 99.515 | 99.589 (228) | 6.574 / 22.192 |
| 1930-10 | desiste | 0/5 | 4.467 | — | — | 7.333 / 24.911 |

O que as séries mostram:
- A frente acaba no primeiro ano: o país novo perde o território. A guerra continua como guerrilha,
  com os armados entre 4 e 7 mil.
- A metrópole perde primeiro porque começa mais perto do limiar: 550 contra 800. Os dois lados
  caem por baixas e por duração em ritmos parecidos.
- Os armados nunca chegam a zero. O recrutamento (25‰ da distância por semana) repõe as perdas,
  e o equilíbrio fica em uns 60% do alvo.
- Na Malásia, a cobertura O3 só se faz com homens da metrópole, cerca de 100 mil (22% do exército
  de terra). Na história eram uns 40 mil britânicos mais as forças locais. Por isso a guerra pesa
  e custa baixas de mais.

**Decisões GC6 a GC8 (perguntas ao dono em 2026-11-19; ele aceitou as recomendadas em
2026-11-28, por não citar; ordem GC6, GC8, GC7):**
- **GC6 — forças locais leais contam como guarnição.**
  - Recomendada (aceita): sim, com peso menor medido. Alternativa: peso inteiro.
  - Junto foi: a força local vale meio soldado; leal = Σ população da comunidade × (1 − apoio da
    comunidade ao movimento).
  - O peso (meio soldado ou a fração armada: um terço na Malásia, um quinto no Quênia) é detalhe
    desta, não da GC8.
  - **Espera** o apoio por comunidade (hoje só há `MovementState.support` por unidade), que é do
    thread de fronteiras.
- **GC8 — a guerrilha cresce onde falta guarnição.**
  - Recomendada (aceita): sim, medida nas conferências da Malásia, da Argélia, do Quênia e da
    Indochina. Alternativa: fica como hoje.
  - A medida de 19/11 já dizia que sozinha ela não muda nenhum desfecho: na Malásia não falta
    guarnição, e a metrópole sai porque o apoio em casa cai.
  - Por isso entra como regra desligada e neutra, com a conferência dos quatro casos, sem forçar
    desfecho.
- **GC7 — o reassentamento da população como decisão do jogador, com os custos humanos na tela.**
  - Recomendada (aceita): sim. Alternativa: só a IA usa.
  - É decisão rara: vai para Agendas, com confirmação e ponto de restauração.
  - A simulação entrega o comando, no fim do enum, e as leituras de custo humano. A tela é da
    interface 2.

**As forças locais leais (GC6, atrás de `loyal_local_forces`, desligada; com `independence` e
`community_support`).**
- **Regra:** os leais de cada comunidade da unidade (o povo da comunidade vezes um menos o seu apoio
  ao movimento, `borders::independence::community_support`, #439) levantam forças locais:
  `local_share` (20 por mil, **valor de desenho**, perto da guarda doméstica da Malásia: cerca de
  150 mil em 1953, um terço armado, de uns 5 milhões de malaios e chineses, pp. 40–41 da fonte
  citada na conferência da Malásia) delas, contadas a meio soldado (`local_weight` 500, a GC6 do
  dono), só na parte do povo que a metrópole controla (`colonial::local_forces`).
- **Onde contam:** na guarnição da cobertura O3 que a IA quer (o que ela desembarca a menos), na
  falta de guarnição da GC8 (espalhadas pelo povo controlado) e na cobertura que pesa a troca de
  baixas da guerrilha.
- **Desligada:** só os homens da metrópole contam, como antes.
- **Medido** (`tests/war_colonial.rs`, `the_loyal_local_forces_count_in_the_garrison`; Malásia em
  revolta em janeiro de 1926, depois do primeiro ano medido por comunidade): em abril, forças locais
  equivalentes a 46.266 soldados; a parte do povo sem a cobertura cai de 866 para 366 por mil.
- **Limite:** o apoio por comunidade é medido em janeiro; uma revolta antes da primeira medida não
  tem linhas e fica sem forças locais até o janeiro seguinte.

**A guerrilha cresce onde falta guarnição (GC8, atrás de `guerrilla_garrison`, desligada).**
- **Regra:** o recrutamento semanal dos irregulares (25‰ da distância ao alvo) fica mais
  rápido na proporção da população da unidade que vive onde os homens da metrópole não chegam à
  cobertura O3 (`hostile`, 20 por mil).
  - Num estado que a metrópole não controla, falta tudo.
  - Num estado que ela controla, os homens são os soldados postos ali mais os desembarcados,
    repartidos pela população que ela segura.
  - A falta de cada estado é 1 − homens/necessidade, entre 0 e 1, pesada pela população
    (`colonial::shortfall`, por mil).
  - O ritmo é multiplicado por 1 + `shortfall_recruit` × falta; `shortfall_recruit` = 1.000 é
    **valor de desenho**: o dobro do ritmo sem guarnição nenhuma.
- **Desligada:** `shortfall_recruit` vai a 0 e o ritmo é o de antes, com a mesma conta inteira.
- **Fora desta fatia:** a guerrilha por falta de guarnição na ocupação comum, porque a resistência
  da ocupação já sobe com a guarnição que falta (O3).
- **Medido** (`tests/war_colonial.rs`):
  - na revolta da Argélia (o Saara do país novo, a guarnição calma), a falta é maior que zero e a
    guerrilha tem mais armados em 8 semanas com a regra;
  - a conferência dos quatro casos até o fim (`gc8_to_the_end`, revolta posta à mão em fevereiro
    de 1925, a IA dosa a expedição à cobertura O3):

    | Caso | Desligada: fim | Ligada: fim | Armados em fev/1926, desligada → ligada | Baixas da metrópole no fim |
    |---|---|---|---|---|
    | Malásia (GBR × MYS) | desiste em out/1930 | desiste em set/1930 | 5.759 → 6.809 (+18 %) | 7.309 → 7.759 |
    | Argélia (FRA × DZA) | desiste em dez/1930 | desiste em nov/1930 | 7.597 → 8.300 (+9 %) | 9.846 → 10.352 |
    | Quênia (GBR × KEN) | desiste em out/1931 | desiste em out/1931 | 4.936 → 5.778 (+17 %) | 6.337 → 6.387 |
    | Vietnã do Norte (FRA × VNM) | desiste em abr/1931 | desiste em jan/1931 | 9.501 → 11.247 (+18 %) | 8.254 → 9.690 |

  - **Como na medida de 19/11, nenhum desfecho muda.** A regra pesa no primeiro ano: a frente
    acaba logo, e o desembarque cobre a falta até o fim do segundo. Depois disso a guarnição não
    falta, e a guerra se decide pelo apoio em casa. A Indochina é a que mais encurta (3 meses),
    porque a Alta Região fica com o país novo no começo e é metade da unidade.
  - Os quatro casos ainda saem curtos contra a história (Malásia 12 anos, Argélia 7,5, Quênia
    cerca de 8, Indochina 8): é a mesma dependência anotada da duração. A GC8 não a corrige e
    não foi feita para isso.

**A colônia que não se rende pela razão de forças (atrás de `colony_fights_on`, desligada).** Com
`ai_peace`, o país sem jogador pede a paz quando a sua força fica abaixo de um terço da do inimigo.
Numa guerra colonial a conta põe a guerrilha contra o exército inteiro da metrópole, e a colônia se
rende na oitava semana qualquer que seja o apoio à guerra dos dois lados. Com a chave, a colônia não
tem esse teste; ela sai quando fica sem ninguém armado, com o apoio abaixo do piso ou com o governo
caído. A metrópole sai como antes. Os rebeldes de uma guerra civil seguem com o teste.

**A revolta de segunda-feira (atrás de `colonial_war_any_day`, desligada).** As forças rodam às
segundas, antes da independência, e abrem a guerra das revoltas com menos de sete dias. A revolta que
cai numa segunda só seria vista sete dias depois e ficava de fora: nenhuma guerra, e a colônia livre
sem lutar. Com a chave, ela também abre a guerra.

**O porto sem guarnição (atrás de `colony_port_held`, desligada).** A partição na revolta promete o
primeiro porto à metrópole "mesmo sem guarnição que pague", mas com zero soldado na unidade ela
entregava tudo. É o caso de toda metrópole sem tropa colonial nos dados de 1925, como a Bélgica no
Congo: sem porto ninguém desembarca, ninguém combate, e a guerra só acaba quando o apoio da colônia
se esgota. Com a chave, o primeiro porto fica com a metrópole também nesse caso. A colônia de um
estado só segue saindo inteira.

**A paz da própria guerra (atrás de `peace_of_the_war`, desligada).** Um tratado assinado entre os
dois líderes nos últimos sete dias encerra a guerra, seja qual for. Um pacto de não agressão assinado
horas antes de uma revolta encerrava a guerra que ela abria. Com a chave, só vale o tratado assinado
depois do dia em que a guerra começou, ou nesse mesmo dia se ele entrega a exigência da guerra ou
parte dela. Limite: a mesa não guarda o dia em que a proposta foi enviada, então um pacto proposto
antes da guerra e assinado depois do começo ainda a encerra. Código em `war::fight::peace_signed`.

**O fogo exato do trecho (atrás de `exact_front_fire`, desligada).** O fogo de um trecho é o do
exército vezes a parte dos homens que está ali. Essa parte era arredondada ao milésimo antes da
conta: abaixo de 1 homem em 2.000 ela virava zero, e um desembarque pequeno de um exército grande
ficava na frente sem atirar. A baixa da semana tinha o mesmo defeito e não saía das formações. Com a
chave, o fogo tem um só arredondamento, no fim, e saem das formações os homens contados como baixa: o
que sobra do arredondamento de uma passa para a seguinte. Vale também para as frentes do jogador e
para as emboscadas da resistência e da colônia. A baixa sai do exército de terra inteiro, com a
guarnição; antes, a parte era medida sem ela e aplicada a todos, o que tirava homens a mais de quem
ocupa. Código em `war::fight::fire_part` e `take_men`.

**Reassentamento (GC7, atrás de `resettlement`, desligada).** É decisão rara do jogador, com os
custos humanos à vista. Código em `war::resettle`; dado em `data/military/war.ron`,
`colonial.resettle`.
- **A ordem** (`GameCommand::Resettle { tag, region }`, comando 57, no fim do enum):
  - vale para um estado da unidade de uma guerra colonial que o país possui e controla;
  - vai para `WarState::resettled` (save 53);
  - o passo semanal da guerra colonial a cumpre, então desligada a ordem fica guardada e não faz
    nada.
- **O ritmo:** o povo do campo do estado na hora da ordem (camponeses e trabalhadores rurais)
  vezes `share` (todo), ao longo de `weeks` (104, dois anos, como o plano Briggs).
- **O efeito:** o movimento recruta `recruit_cut` (80 %) menos entre os que foram movidos, porque
  ficam fora do alcance da guerrilha.
- **Os custos:**
  - dinheiro: `cost_years` (meio ano) do PIB por cabeça do dono para cada pessoa movida, do
    tesouro para os poupadores (quem constrói e quem é pago). O dinheiro do mundo não muda;
  - vidas: `deaths_per_mille` (20 por mil ao ano) dos movidos morrem de fome e doença nos campos;
  - apoio: a mobilização do resto da unidade sobe `resentment` (300) vezes a parcela da unidade
    que foi movida.
- **O que a tela lê**, por ordem (`Resettlement`): a meta, os movidos, os mortos e o dinheiro gasto.
  `resettle::moved_share` dá a parcela da unidade.
- Os casos dão quantas pessoas foram movidas, não as taxas: a Malásia (Briggs, 1950–52) cerca de
  500 mil nas "novas aldeias", e a Argélia (reagrupamento) cerca de 2 milhões. **Todos os números
  são valores de desenho.**
- **Medido** (`tests/war_colonial.rs`, `resettlement_moves_people_and_costs`). O Reino Unido
  reassenta os Estados Malaios Federados, que a guarnição manteve na revolta. Em meio ano:
  - movidos 207.662 de 830.568, com 1.074 mortos;
  - a guerrilha fica com 4.940 homens, contra 4.976 sem a ordem (−0,7 %), porque o
    ressentimento quase anula o corte enquanto só uma parte da unidade foi movida;
  - desligada, a ordem fica guardada e nada se move.

**Forças locais e a política contra a base do movimento (desenho para a fatia depois do C2).**
É uma fatia só, com a guerrilha por falta de guarnição fora da guerra colonial (a ocupação comum).

*O que conta como força local:*
- polícia e guarda doméstica recrutadas na própria unidade, ou no território ocupado;
- tropa nativa regular sob comando da metrópole.

Casos, com fonte:
- **Malásia** (Komer, *The Malayan Emergency in Retrospect*, RAND R-957-ARPA, 1972):
  - polícia regular: 10 mil em 1948, cerca de 28 mil no fim de 1952, dos quais 2.488 chineses, "mostly Malay" (p. 38);
  - policiais especiais: 29.700 no fim de 1948 e 40 mil no fim de 1951; polícia auxiliar: 47 mil no fim de 1949 (p. 40);
  - guarda doméstica: 99 mil no fim de 1951. Em 1953, cerca de 50 mil chineses e 100 mil malaios e aborígines, com **um terço armado**; 152 mil no fim de 1955 (pp. 40–41);
  - o partido comunista vinha "almost exclusively" da minoria chinesa, cerca de 38% da população (pp. 1 e 6).
- **Argélia** (Faivre, *Les combattants musulmans de la guerre d'Algérie*, pp. 251–252, reproduzido no rapport Ceaux, *Aux harkis, la France reconnaissante*, 2018, p. 11), máximos:
  - 63 mil harkis, 8.500 GMS, 19.700 moghaznis, 62 mil nos grupos de autodefesa e 7.600 nas unidades territoriais e Aassès.
- **Quênia:**
  - guarda doméstica de cerca de 25 mil homens com cerca de 5 mil armas de fogo, ou **um quinto armado** (HC Deb 22 jul. 1954, vol. 530, c. 1590);
  - 10 mil kikuyu alistados em fevereiro de 1953 (HC Deb 25 fev. 1953, vol. 511, c. 2067);
  - era recrutada entre kikuyu, embu e meru, a mesma base do movimento. A fonte é o working paper de Branch (2005, p. 3), que pede para não ser citado; fica como pista até achar a página no livro dele.
- **Outros:** os auxiliares das ocupações (a Schutzmannschaft no Leste), sem número aqui.

*De onde vêm:*
- da parte da população da unidade que não apoia o movimento: 1 − apoio do proclamado, ou a
  resistência baixa da ocupação;
- **a fonte certa é o apoio por comunidade**: leal = Σ população da comunidade × (1 − apoio dela ao
  movimento). Isso dá os harkis e a guarda kikuyu, que vinham da própria base do movimento. É
  dependência do modelo de independência, que hoje guarda um só apoio por unidade (ver
  "Dependências de outros donos"). Até lá, vale 1 − apoio da unidade;
- **teto: 40 por mil da população controlada.** É a estimativa de antes, agora com âncora: cerca de
  220 mil entre polícia, policiais especiais e guarda, para cerca de 5,5 milhões na Malásia de 1953
  (Komer, pp. 38–41). A conta é minha, e a população ainda está sem página;
- recrutadas aos poucos, uma parcela por semana, com teto em uma fração dos homens em idade de
  serviço dessa parte.

*Quanto custam:*
- soldo e equipamento leve (a unidade `garrison`), pagos pelo orçamento militar da metrópole;
- contam na cobertura com um peso menor que o da tropa da metrópole. Há dois candidatos, à espera do dono:
  - **meio soldado:** valor de desenho, sem fonte;
  - **a fração armada:** um terço na Malásia (Komer, p. 41) e um quinto no Quênia (Hansard, 1954). Tem fonte, e é a candidata melhor;
- não entram no exército de terra para a G8: não amarram a metrópole nem pesam na duração da
  guerra;
- o jogo também os torna alvo: a guerrilha mata mais deles, e o movimento ganha apoio quando a
  milícia é dura (a resistência sobe pela extração, como em O1).

*A política contra a base:* o reassentamento (plano Briggs, 1950–52, cerca de 500 mil
moradores de áreas rurais nas "novas aldeias") e o reagrupamento na Argélia (≈ 2 milhões).
- O efeito: corta o recrutamento do movimento numa parte da população.
- O custo: dinheiro e o apoio do proclamado, que sobe entre os reassentados.
- É uma decisão de Agendas, com prazo e custo.

*O que o jogador decide:* quantas forças locais recrutar (ordem com teto, como a expedição) e se
aplica o reassentamento.

*Conferência que a fatia deve passar:* a Malásia em reconquista, com o apoio britânico acima de
300 por mais de 10 anos, sem forçar o número.

**G8, duração pelo empenho (decidida pelo dono em 2026-11-19, opção A).** O peso da duração no
apoio passa a ser a parcela do exército de terra empenhada na guerra × `commitment_factor` (3, em
dados), até 1. A regra é geral, atrás de `support.duration_by_commitment`, ligada dentro de
`war`.
- Hoje ela só reduz o peso da metrópole cujas guerras são todas coloniais. Qualquer outra guerra
  empenha o exército inteiro e pesa 1.
- A Alemanha de 1914–18 não muda.
- **Vietnã:** 540 mil de cerca de 1,5 milhão é uma parcela de 0,36, que com fator 3 dá peso 1. O
  alvo fica em 308 no ano 5 e em 273 no ano 6: a paz vem entre o quinto e o sexto ano, como no
  caso do dono.
- Com fator 2 o peso era 0,72, e a paz só vinha no oitavo ano.
- O teste `duration_by_commitment_keeps_the_owners_cases` imprime os dois fatores e assere o
  caso do dono com o fator dos dados.

**IA da metrópole.** Luta até o apoio cair abaixo de 300 e então desiste. Não abandona cedo nem
dosa a expedição; isso fica anotado para a fase 6.

**Jogador.**
- Na tela de exigência, a recusa avisa que a revolta vira guerra colonial e que há ponto de
  restauração antes da resposta (o `Reason::Demand` que já existia). Também diz quais estados as
  tropas atuais seguram e qual proclama (`DemandView::held`).
- O diário (Agendas, grupo Forças) mostra "Um país nasceu em revolta", com os combatentes, os
  armados e os desembarcados. Também lembra que a troca de país fica no ⋯ da tela de Campanhas
  (C4).
- A expedição é decisão nova: `SetExpedition`, com tela na janela "Guerra" e linha em
  `player_commands` e na wiki ("O que o jogador decide"). A postura nos segmentos usa o comando de
  sempre.

**Decididas pelo dono em 2026-11-19, todas na recomendação:**
- GC1: as formações coloniais desertam pela mobilização (`defect: true`).
- GC2: o país novo começa em 800 de apoio.
- GC3: metade das armas no nascimento.
- GC5: o movimento após a reconquista é dado, 500‰ da marca.

**Código das fronteiras tocado** (o thread está em pausa): `independence.rs` ganhou
`IndependenceSetup::partition` (com `war`), o corte em `release(How::Revolt)` e
`DemandView::held`.

#### O rival da metrópole na guerra colonial (TG1, chave `rival_aid`, desligada)

Decisão do dono em 2026-12-02 ("recomendadas"): o rival da metrópole ajuda o país novo com
equipamento e pressão diplomática, sem entrar na guerra. A alternativa, os acordos chamarem
aliados como numa guerra entre Estados, ficou de fora. Código em `crates/bf-sim/src/war/rival_aid.rs`;
valores em `data/military/war.ron`, `colonial.rival_aid` (VALORES DE PROJETO). Precisa de `war`;
carrega as relações com ela.

- **O rival:** a cada mês, para cada guerra colonial em curso, é o país sem jogador mais hostil
  à metrópole (escala das relações, ao menos `hostility_min`, 150), com PIB de ao menos um décimo
  do dela (`gdp_min`), e que não luta nessa guerra. Exemplos: o Egito e o bloco do Leste com a
  FLN; a China com o Viet Minh desde 1950; a pressão americana sobre a Holanda na Indonésia
  (1949) e sobre a Grã-Bretanha e a França em Suez (1956).
- **O equipamento:**
  - O rival manda aos irregulares as armas que lhes faltam, do próprio estoque (o depósito
    primeiro, depois as formações).
  - Por mês e por bem, manda no máximo 1 % do que tem (`stock_share`) e um décimo do que falta
    (`lack_share`).
  - As forças do rival recompram no próprio mercado o que deram: a ajuda custa ao rival o preço
    das armas.
- **A pressão:** o apoio à guerra da metrópole cai 10 pontos por mês (`pressure`), nos grupos e
  no valor nacional. O passo semanal rumo à meta puxa o apoio de volta; enquanto a pressão dura,
  ele fica mais baixo.
- **Fora da regra:**
  - O rival nunca entra na guerra.
  - O jogador não é rival pela regra: decide a própria ajuda quando houver o comando.
  - A rota até a colônia não conta: a ajuda chega mesmo com o mar fechado.
- **Nada novo no save:** o rival sai das relações a cada mês.

**Medida de 1925 a 1933.** A Argélia (FRA) e a Malásia (GBR) revoltam-se em fevereiro de 1925,
como em `war_colonial.rs`. Saídas: `target/tg1/data-rung.txt` (degrau de 150) e
`target/tg1/rung-100.txt` (degrau de 100), do teste ignorado `a_colonial_war_with_the_rival` em
`tests/rival_aid.rs`.
- **Com o degrau de 150, a França não tem rival em 1925:** a URSS e a China ficam em 141 de
  hostilidade.
- **A Grã-Bretanha tem a Argentina como rival:** é a reivindicação das Malvinas, já que só entram
  os países com PIB acima do piso.
  - O apoio britânico fica 49 a 64 pontos mais baixo.
  - A Grã-Bretanha desiste em 1930, um ano antes da rodada sem a chave.
- **Com o degrau de 100, o Japão é o rival da França:**
  - Em 1927 a Argélia tem 5.578 irregulares armados de 8.108, contra 4.226 de 8.065 sem a chave.
  - A França desiste em 1930, também um ano antes.
- **O que pesa é a pressão:** as armas mudam pouco, porque o país novo nasce com metade delas
  (GC3) e o recrutamento é o que falta. O rival de 1925 sai das relações de 1925, sem a Guerra
  Fria, que é o caso histórico da regra.

#### Guerra civil com território (FN2, chave `civil_war`, desligada)

Decisão do dono em 2026-12-03 ("recomendadas"): a guerra civil reusa a guerra colonial dentro do
país. Código em `crates/bf-sim/src/war/civil.rs`; valores em `data/military/war.ron`,
`colonial.civil` (VALORES DE PROJETO). Precisa de `war` e da política.

- **A proclamação:**
  - O gatilho é o movimento por mudança de regime (`regime_change`) passar de `mark` (400 por
    mil) num país com legitimidade de no máximo `legitimacy_max` (500).
  - O país precisa ter um candidato rebelde (`pairs`), não estar em guerra e não ter já a forma
    de governo do movimento.
  - Os pares de hoje: China com a República Soviética da China (`CSR`) e Espanha com a Espanha
    Nacionalista (`NSP`), candidatos novos em `data/borders/candidates.ron`.
  - Os rebeldes tomam os estados onde o governo tem menos soldados por pessoa, até a gente
    deles chegar à parte do movimento no país. A capital fica sempre com o governo, e os
    rebeldes levam ao menos um estado.
- **A guerra, uma semana depois:**
  - Abre como a guerra colonial: o governo exige a união de volta e a frente é por terra.
  - Os rebeldes lutam com irregulares, recrutados só entre a gente do movimento (o
    recrutamento colonial vezes o apoio na proclamação).
  - A parte do exército que passa para os rebeldes é `defect` vezes o movimento: com 1.000,
    toda a parte do movimento. As formações coloniais ficam nas colônias.
- **As duas saídas:**
  - **O governo desiste** (o apoio abaixo do limiar de paz): os rebeldes vencem. O país toma a
    forma de governo do movimento e os estados rebeldes voltam a ele. O país rebelde é o regime
    novo do país, não um país novo.
  - **Os rebeldes perdem** (a união, assinada na mesa): o movimento recomeça de
    `after_defeat` (metade) do apoio que tinha na proclamação. Nenhum estado vira colônia.
- **Nada novo no save:** a guerra civil é o registro colonial cujo candidato é um rebelde de
  `pairs`.

**Medida.** Testes em `tests/civil_war.rs`. A Espanha recebe o movimento em 600 por mil em
fevereiro de 1925, posto à mão; legitimidade fora do teste.
- **Proclamação:** os rebeldes tomam 10 regiões, com 632 por mil da gente; o governo fica com 9,
  Madri entre elas. Nascem com 4.349 irregulares (1.957 armados) e uma parte do exército.
- **Saídas:** as duas foram cobertas.
  - Com o limiar colonial do apoio em 250, o governo desiste em março de 1925 e a Espanha passa
    à forma de governo do movimento.
  - Com o apoio inicial dos rebeldes em 200, eles pedem a união; depois dela o movimento fica
    em 300 por mil.
- **Rodada natural de 1925 a 1950** (teste ignorado `conference`,
  em `tests/civil_war.rs`): nenhuma guerra civil.
  - O movimento fica em 0 na China e na Espanha os 25 anos.
  - A legitimidade espanhola cai de 955 para 0 em 1940, mas a causa do movimento pede também
    desemprego de ao menos 15 %, e o desemprego da rodada não chega lá.
  - **Dependência:** a regra espera o movimento crescer, isto é, a calibração do desemprego e da
    crise de 29 (thread de calibração).
- **A tela** (Agendas, grupo Forças armadas; `bf-client/src/journal.rs`, `civil_entries`).
  Todos os jogadores veem uma entrada própria, "Guerra civil na Espanha: a Espanha Nacionalista se proclamou", com o artigo do nome do país (`.article`).
  Antes, a guerra civil aparecia como "país nasceu em revolta", com o texto da independência.
  A entrada mostra:
  - **a proclamação**, em "O que abre": o apoio ao movimento na proclamação contra `mark` e a
    legitimidade do governo contra `legitimacy_max`;
  - **os lados**, na causa: o governo na forma de governo em vigor quer a união de volta, e os
    rebeldes querem a forma do movimento;
  - **as forças**:
    - os estados de cada lado, só os da metrópole;
    - os irregulares dos rebeldes e quantos deles estão armados;
    - os soldados do exército que passaram aos rebeldes;
    - os soldados do governo;
  - **as duas saídas**, em "O que fecha":
    - o governo desiste: o apoio à guerra fica abaixo do limiar de paz do apoio à guerra, e o
      país passa à forma do movimento;
    - os rebeldes perdem: os irregulares armados chegam a zero e a união é assinada na mesa. O
      movimento recomeça de `after_defeat` do apoio da proclamação;
  - como jogar pelo outro lado: o menu "⋯" da tela de Campanhas.
  - Prints 430 (`tests/shots_civil_war.rs`). Teste de layout e do leitor em
    `tests/civil_war_layout.rs`: a Espanha, com o movimento posto à mão acima da marca.

### A metrópole desiste pela conta (FN20), desligada

Chave `colonial_cost` (`data/rules.ron`, desligada; só com `war`; `war::colonial::too_costly`).
Sem save e sem comando. Escolha do dono em 2026-12-03 (FN20).

**O processo real.** O custo de segurar a colônia se acumula ano a ano (homens no ultramar, gasto
militar, perdas); a decisão do governo é discreta, quando a conta vira. Até aqui o jogo só tinha a
saída pelo apoio à guerra (a metrópole desiste abaixo do limiar de paz).

**A regra.** Toda semana de guerra, a metrópole sem jogador numa guerra colonial desiste quando o
custo do ano passa o valor do ano, os dois em dinheiro:
- **valor**: o que a unidade inteira mandaria à metrópole, o valor adicionado das regiões vezes o
  tributo colonial das leis dela (`independence::colony_income`, o mesmo valor da conta da
  independência);
- **custo**: os homens presos na unidade (`Colonial::commitment`, por mil dos homens de terra)
  vezes o gasto militar do ano (o teto militar da semana, `econ::public::military_room`, vezes 52).

A desistência é a mesma de hoje (`colonial::end`): os estados que a metrópole ainda tem na unidade
vão ao país novo, que ela reconhece. A conta é em dinheiro, não em fração do PIB: as duas parcelas
ficam perto de meio ponto do PIB, e a fração do jogo tem resolução de um décimo de ponto (na
primeira medida, Argélia deu 0,60 contra 0,60 por cinco anos).

**O gancho na guerra:** um termo a mais em `wants_out` (`war/support.rs`), só para quem não é o
jogador, atrás da chave. A guerra civil (FN2), que corre como guerra colonial, fica de fora: o
governo não pesa o próprio país como colônia.

**A medida** (`war_colonial.rs`, conferências `algeria_to_the_end`, `malaya_to_the_end` e as
mesmas com `_cost`; saídas em `target/fn20/`; valor e custo em % do PIB do ano anterior):

| | sem a chave | com a chave | valor / custo na primeira semana |
|---|---|---|---|
| Argélia (revolta em fev. 1925) | França desiste em dez. 1930 (5,9 anos) | França desiste em dez. 1925 | 0,551 / 0,042 |
| Malásia (revolta em fev. 1925) | Inglaterra desiste em out. 1930 | Inglaterra desiste em jan. 1926 | 0,296 / 0,016 |

O custo começa baixo e sobe com os homens desembarcados até passar o valor em menos de um ano.
Sem a chave, um ano depois da revolta, a França tem 135.221 homens desembarcados na Argélia e a
Inglaterra 53.000 na Malásia (as mesmas rodadas).

**Contra a história:** a França lutou na Argélia de 1954 a 1962, e a Inglaterra venceu na Malásia
(a independência de 1957 foi por acordo). Com a chave, as duas desistem em menos de um ano. Não
ajustei nada para acertar as datas. **Dependência para a calibração:** o valor da colônia no jogo
é só o tributo sobre o valor adicionado. Ficam de fora o comércio com a metrópole, o capital
investido, os colonos (a Argélia tinha departamentos franceses) e o prestígio, que pesaram mais
que o tributo nos casos reais.

**Testes:** `war_colonial.rs`, `the_metropole_gives_up_a_war_that_costs_more_than_the_colony`
(com a chave a Inglaterra desiste da Malásia e o país novo fica com tudo; sem a chave, na mesma
semana, a guerra segue). Desligada, o hash de 10 anos é o do main.

### O valor da colônia (FN20b), desligada

Chave `colonial_value` (`data/rules.ron`, desligada; só junto com `colonial_cost`;
`borders::independence::colony_terms`). Sem save e sem comando. O dono aprovou em 2026-12-03
(FN20b), com a chave filha e com os colonos contando só como valor.

**O processo real.** O que a metrópole perde ao sair não é só o tributo. Perde também:
- o mercado cativo (a colônia compra dela);
- a renda dos donos das fábricas e da terra (companhias e colonos);
- a renda dos colonos, que eram cidadãos dela: a Argélia tinha departamentos franceses.

**A regra.** O valor da conta da FN20 passa a somar quatro termos, em dinheiro por ano:
- **tributo**: o de antes (`colony_income`).
- **comércio**: o gasto da gente da colônia (a renda das pops) × `trade_share` × a margem da
  indústria da metrópole (lucro sobre valor adicionado das fábricas dela fora da colônia, entre 0
  e 1). É o lucro do mercado cativo, não o comércio inteiro.
  - `trade_share` vale 300, **valor de desenho, conta minha**: a Argélia comprou 82 % das suas
    importações da França em 1961 (Bienek, 2024, *The effect of the nature of the decolonisation
    process on postcolonial trade*, LSE Economic History Student Working Papers 024, p. 14,
    tirado das *Direction of Trade Statistics* do FMI). Vezes importações de uns dois quintos do
    gasto, número para o qual não achei fonte.
- **capital**: a renda dos capitalistas e proprietários das regiões da colônia. No jogo, é para
  eles que vai o lucro das fábricas e da terra de lá.
- **colonos**: a renda das outras profissões da colônia que são da cultura principal da metrópole
  (`influence::main_cultures`, pelas linhas de comunidade da demografia). A linha "outras
  minorias" fica de fora, e os donos também, porque já estão no termo do capital.

**A medida** (`war_colonial.rs`, `algeria_to_the_end_value` e `malaya_to_the_end_value`; saídas
em `target/fn20b/`; % do PIB do ano anterior, em fevereiro de cada ano):

| | tributo | comércio | capital | colonos | valor | custo | fim |
|---|---|---|---|---|---|---|---|
| Argélia 1925 | 0,551 | 0,815 | 0,706 | 0,146 | 2,218 | 0,042 | |
| Argélia 1930 | 0,612 | 0,779 | 0,632 | 0,157 | 2,180 | 0,635 | França desiste em dez. 1930, pelo apoio à guerra |
| Malásia 1925 | 0,296 | 0,499 | 0,438 | 0 | 1,234 | 0,016 | |
| Malásia 1930 | 0,317 | 0,525 | 0,426 | 0 | 1,268 | 0,837 | Inglaterra desiste em out. 1930, pelo apoio à guerra |

**O que muda contra a FN20.** O valor sobe a cerca de quatro vezes o tributo, e a conta deixa de
virar. As duas metrópoles voltam a desistir na mesma data de quando a chave `colonial_cost` está
desligada, pelo apoio à guerra. Na Malásia o custo chega a dois terços do valor em 1930. Na
Malásia não há colonos: os britânicos de lá são poucos, e chineses e indianos não são da cultura
da metrópole.

**Contra a história,** sem ajuste: a França lutou na Argélia de 1954 a 1962, e a Inglaterra venceu
na Malásia. No jogo, as duas desistem em menos de seis anos, agora pelo apoio à guerra, e não mais
pela conta.

**Candidato** (fatia seguinte, anotado como pediu o orquestrador): os colonos também como custo de
sair, pela inércia política, e não só como valor.

**Teste:** `the_colony_is_worth_more_than_its_tribute`. Com as duas chaves, cada termo é positivo
e a conta usa a soma deles; só com `colonial_cost`, não há termos.

**Tela (FN20 e FN20b):** na janela Guerra, no cartão da expedição da guerra colonial do jogador,
"A conta da colônia" põe o valor por ano contra o custo por ano, em duas barras na mesma escala.
Com `colonial_value`, as quatro parcelas vêm embaixo (tributo, comércio, capital e colonos). Uma
frase diz o que um governo da IA faria. Não aparece na guerra civil (FN2). Testes `bf-client`
`colony_account` e `colony_account_layout`, print 424. Na Malásia, em fevereiro de 1925, a
colônia vale US$ 5,4 bilhões por ano e a guerra custa US$ 71,9 milhões; os colonos dão zero.

### A memória da guerra (FN8), desligada

Chave `war_memory` (`data/rules.ron`, desligada; só com `war`; `war::memory`). Save 66:
`GameWorld::war_memory` (no hash só quando há memória). Escolha do dono em 2026-12-03 (FN8).

**O processo real é por coorte.** Quem viveu a guerra guarda a lembrança e a leva quando morre;
quem nasce depois não a traz (nesta primeira versão, nada é transmitido). Por isso a memória não
some num prazo fixo: cai a cada mês na proporção das mortes do país no mês, a taxa que a demografia
do jogo mede (`demography::Vital::deaths`, ponderada pelas pessoas de cada região).

**A regra.**
- Por par (país, contra quem), duas memórias, de 0 a 1 (guardadas em milionésimos para o decaimento
  mensal não se perder no arredondamento): a das **perdas** e a da **ocupação**.
- Em guerra, todo mês, a memória do país contra o líder do outro lado é no mínimo o que a guerra
  já fez: os mortos do país na guerra por milhão de habitantes (inteira em `killed_full`, 30.000 por
  milhão, valor de desenho da ordem das piores perdas nacionais da Primeira Guerra) e a parte do
  povo sob o inimigo (inteira com todo o povo). São as mesmas medidas que o apoio à guerra lê
  (`war::record`).
- **Hostilidade:** termo próprio nas relações (`weights.memory`, 300, valor de desenho igual ao da
  minoria): a maior memória de um contra o outro.
- **Revisionismo:** a memória de ocupação é uma ferida como a terra perdida. Em janeiro, o
  `lost_territory` que a política lê é no mínimo a maior memória de ocupação do país. Entra por
  ali, e não como indicador novo, porque as causas de um movimento valem todas juntas: um indicador
  a mais seria mais uma condição, e o revisionismo ficaria mais difícil, não mais fácil.
- O antiguerra em paz (a memória das perdas de quem venceu) fica para a fatia seguinte.

**A medida** (`war_colonial.rs`, `memory_measure`, e `war_memory.rs`, `occupation_measure`; saídas
em `target/fn8/`):
- **Argélia** (revolta em fev. 1925, a França desiste em dez. 1930): a memória das perdas da
  Argélia contra a França sobe a 135 ‰ (jan. 1931) e cai a 100 em 1941, 79 em 1950 e 62 em 1960.
  As mortes da Argélia no jogo vão de 2.788 a 1.621 por milhão ao mês. A da França é quase nula
  (0 ‰), porque seus mortos são poucos para o tamanho do país. A Argélia não tem memória de
  ocupação: os estados que a França segura são franceses de direito.
- **Polônia** (declara à Tchecoslováquia em mar. 1925; um aliado dela toma terra polonesa): 2,9 %
  do povo sob o inimigo dão memória de ocupação de 29 ‰, que cai a 25 em 1932 e 20 em 1945
  (paz forçada em out. 1925). O revisionismo polonês fica em zero: a causa pede terra perdida de
  ao menos 50 ‰ e desemprego de ao menos 80 ‰.
- **O ritmo do decaimento sai das mortes do jogo:** nas medidas, de 16 a 33 mortes por mil ao ano
  (1.366 a 2.788 por milhão ao mês). A memória da Argélia cai à metade em 26 anos (135 em 1931,
  66 em 1957); a da Polônia, de 29 a 20 em 20 anos. É a ordem de uma geração.

**Testes:** `war::memory` (o termo é a maior memória de qualquer um contra o outro),
`war_colonial.rs::the_war_leaves_a_memory_on_both_sides` e
`war_memory.rs::an_occupation_leaves_its_memory` (com a chave há memória; sem ela, nada). Desligada,
o hash de 10 anos é o do main.

**Tela:** no painel do país, em "Poder e relações", a seção "Memória da guerra" lista contra quem
o país lembra, os mortos e o povo sob o inimigo, em ‰ de uma memória inteira, os maiores
primeiro (até cinco). O termo "memória da guerra" entra na linha de hostilidade do par. Teste
`bf-client` `occupation_layout`, print 423.

### Tela (esboço, para o thread de interface)

Lida do estado que o tick grava, sem refazer a semana:
- **Guerra:** os lados (`world.war.conflicts.wars`: `side_a`, `side_b`, o líder primeiro), as
  semanas desde `since`, a exigência em jogo.
- **Apoio à guerra, primeiro na tela** (`fighting.support_of(país)`, G4):
  - o valor, de 0 a 1.000 por mil, com os dois limiares: paz (300) e colapso (100);
  - os termos da semana (`terms`): partida, baixas, duração, privação, território, curso da frente
    e o alvo, que é a soma deles;
  - o apoio de cada grupo de interesse (`groups`, na ordem do catálogo) e o seu peso na média;
  - a contagem (`countdown`: semanas até o governo cair), visível enquanto o apoio estiver abaixo
    do colapso. Nessas semanas o jogador ainda pode fechar a paz nos próprios termos;
  - depois da queda (`fallen`), o que caiu. `Regime`: uma forma de governo nova, por exemplo
    a monarquia que vira república; a reputação de segurança cai pela metade (P3). `Cabinet`:
    numa república cai o gabinete e a forma fica; não há corte de reputação. Nos dois casos, o
    governo que vem pede a paz: com o jogador, a proposta sai sozinha na mesa, e o texto diz
    "o governo caiu; o novo governo pede a paz".
- **Ocupação, por região ocupada** (`fighting.occupied`, G3): as semanas, a resistência, a
  guarnição mantida sobre a necessária e o que o ocupante levou na semana (`taken`).
- **Devastação** (`fighting.wrecks`): a parte dos níveis de edifício destruída e os civis mortos.
- **Frente, uma por inimigo:** a postura (`fighting.posture(país, inimigo)`, padrão manter) com o
  comando `SetPosture { tag, enemy, attack }`; as perdas acumuladas (`fighting.losses`, homens);
  os segmentos da última semana (`fighting.last_week`: estados `from` e `into`, países `a` e `b`,
  e o `outcome` com `engaged`, os `terms` dos dois lados, número, equipamento, treino,
  suprimento, terreno e ar, o `power`, as `losses` e o `advance_km`).
- **Avanço:** `fighting.advance` por segmento, como barra até `depth_km` do estado (metade do lado
  de um quadrado da sua área), quando o controle muda.
- **Lente no mapa:** o controle (`fighting.control`: região e ocupante) e a linha da frente (os
  segmentos da última semana).
- **Terceiros:** as chamadas dos acordos (fatia B, W4) seguem na tela da crise e no diário.
- **Paz:** a proposta vai pela mesa de tratados (`ProposeTreaty`); assinada entre os líderes dos
  dois lados, a guerra acaba, a ocupação entre eles termina e quem fica sem guerra desmobiliza.

### Ritmo da frente

O avanço semanal de um segmento é a velocidade-base da mobilidade × o terreno × o fator da
densidade × (1 − defesa/ataque). O que decide o ritmo:
- **Densidade do defensor por km de frente.** A largura do segmento é a fronteira real entre os
  dois estados, em `assets/map/borders.ron` (`bf-mapgen borders`, lido uma vez na carga).
  - Uma linha cheia tem 600 homens por km, cerca de uma divisão a cada 25 km, o mínimo de uma
    defesa coerente (Mearsheimer, 1989). Nela o atacante anda na velocidade-base.
  - O fator é o quadrado da razão entre a linha cheia e a densidade, entre 0,1 e 1,75. Uma
    linha densa como a do Somme (3.300 homens por km) desce ao piso; uma rala deixa a frente
    correr até 1,75 vez, a perseguição a pé de um exército quebrado.
- **Entrincheiramento.** Um segmento parado (menos de 2 km na semana) cava semana a semana
  (`Fighting::still`) e fica cheio em 10 semanas. Um segmento que anda recomeça do zero. A
  fortificação cheia dobra o terreno do defensor: trincheira com arame e metralhadora.
- **Postura da IA por segmento.** A IA ataca onde o seu fogo no segmento é pelo menos 1,5 vez
  o do inimigo ali (G5): é superioridade local, e dois países parelhos ainda atacam onde o outro
  está mais ralo.
- **Mobilidade (passo 3).** O exército anda no ritmo da maioria dos seus homens de terra
  (`war::fight::majority_mobility`): a classe de mobilidade que soma mais homens; as guarnições
  ficam fora, porque não saem do posto, e no empate vale a mais lenta. Na vida real, a maior
  parte do exército alemão de 1940 ia a pé atrás dos blindados, e a infantaria segura o conjunto.
- **Perseguição (passo 6).** Um lado que avançou num segmento na semana anterior e o ataca nesta
  com 1,5 vez o poder do defensor (`front.pursuit_ratio`, a mesma razão com que a IA ataca, valor
  de desenho) não empurra mais uma linha: o defensor está se desfazendo. O atacante anda na
  velocidade de marcha da sua mobilidade no terreno, sem o freio da densidade
  (`calc::pursuit_km`). Na vida real é a perseguição que transforma uma vitória em centenas de
  quilômetros: a Polônia de 1920 do Berezina ao Vístula, a França de 1940 depois de Sedan. A
  primeira semana ainda é a linha empurrada; a perseguição vem da segunda em diante. Não há
  estado novo: o avanço da semana anterior é o que `Fighting::last_week` já guarda.
- **Concentração das tropas móveis (item 12, feito).** Um exército de segunda geração põe a sua
  classe móvel (cavalo, rodas ou lagarta, a que tem mais homens) no segmento onde o inimigo é mais
  fraco por km, o mesmo que a terceira geração escolhe como foco, sem concentrar os outros homens.
  - O segmento anda no ritmo dessa classe quando os homens dela ali são pelo menos `mobile_share`
    dos homens do segmento (`fight::concentrated_mobility`). **Valor de desenho:** um terço; a
    fonte fica para a calibração.
  - A ruptura e o aproveitamento em profundidade continuam só da terceira geração: a segunda
    concentra para empurrar e perseguir.
  - A terceira geração segue como antes: o foco recebe a classe móvel.
  - **Tela:** cada segmento da semana (`Fighting::last_week`) traz a mobilidade de cada lado ali e
    a parcela dos homens dele na classe móvel. Não entram no save: depois de um load, voltam na
    semana seguinte.
  - **Casos de `front_pace`, medidos e não ajustados:** 
    - Polônia de 1920, a cavalo: 45,9 km por semana (faixa de 40 a 150). Passa; antes, a pé, eram 26.
    - Polônia de 1939: 210 km por semana sobre rodas e em lagartas (faixa de 60 a 200). Fica
      acima, ignorado com o motivo: o caso põe todos os atacantes do segmento sobre rodas, e em
      1939 as divisões móveis eram minoria dos homens de cada eixo, com a infantaria atrás.
      Se um terço é a linha certa (`mobile_share`) fica para a calibração.
    - França de 1940: segue ignorada. Precisa da ruptura da terceira geração, que a Alemanha do
      jogo não alcança até 1940 (rádio lento e `armored_warfare`; ver "Calibração prevista").

### Geração do exército (passo 4, rascunho atrás de `war`)

Cada exército é de segunda geração (frente linear, fogo e desgaste, comando do centro) ou de
terceira (unidades que agem pela intenção do comandante, concentração num ponto, ruptura e
aproveitamento). A geração sai da **prontidão**, somada termo a termo (`rules.ron`, `doctrine`).
Ela sobe a 650 e só cai abaixo de 450, para não oscilar. É lida no começo de cada mês, só com a
chave `war` ligada; com ela desligada nada disso existe e o hash não muda.

| Termo | Peso | De onde sai no jogo | O que o jogador faz em paz |
|---|---|---|---|
| Oficiais formados para agir pela intenção | 350 | com tradição registrada (G7, decidida pelo dono em 2026-11-19): a parcela do corpo de oficiais formada na doutrina, que muda uma turma por ano; sem tradição: metade da alfabetização da metrópole | pesquisar `armored_warfare` (a escola passa a ensinar a doutrina) e treinar (a turma se espalha na medida do treino); alfabetizar, para quem não tem tradição |
| Treino | 200 | treino médio das formações de terra | manter o exército treinado (o recruta novo dilui o treino) |
| Rádio | 100 | parcela dos homens em geração de equipamento posterior à de 1925 | modernizar (a sobra do orçamento militar troca a geração, fatia A) |
| Motorização | 150 | parcela dos homens em roda ou lagarta | encomendar formações mecanizadas e blindadas (A2) |
| Experiência | 200 | semanas de guerra, cheia em 52, meia-vida de 5 anos | — (vem da guerra) |
| Controle político (subtrai) | 400 | troca da forma de governo nos últimos 5 anos: cheio na troca, some no fim | não trocar de regime às vésperas da guerra |

O regime em si não entra: o exército alemão de 1939–41, sob ditadura, comandava por missão; o
francês de 1940, sob democracia, lutava a batalha metódica do centro.

**Na guerra.** Um exército de terceira geração:
- põe seis décimos dos homens livres no segmento de foco, o mais fraco por km
  (`doctrine::allocate_front`);
- manda para lá as tropas móveis (a classe de cavalo, roda ou lagarta com mais homens);
- rompe o segmento quando o seu poder passa de 3 vezes o do defensor e avança além da linha a 2
  vezes a velocidade-base (`doctrine::breakthrough`).

Sem combustível (abaixo da metade do pedido) ele luta como de segunda.

**Cultura de comando (G7: o dono escolheu (a) em 2026-11-19).** O dado é o de 1925, a
instituição daquele ano, com fonte em `rules.ron`:
- Alemanha 700: a Reichswehr de Seeckt;
- Reino Unido 400;
- União Soviética 350: antes das operações em profundidade;
- França 200: a instrução de 1921 e a batalha metódica.

O que cada exército vira depois sai do jogo:
- uma turma por ano, 1/25 do corpo, sai formada no que a escola ensina, na medida do treino;
- a escola ensina a doutrina nova quando o país tem `armored_warfare` em estágio industrial;
- a derrota (governo caído) dobra a velocidade da revisão por 10 anos; a vitória não.

Quem não tem dado lê metade da alfabetização do povo (`untraditioned_share`, valor de desenho):
um corpo escolarizado, sem a doutrina de uma escola de estado-maior. Sem esse desconto, a Polônia
de 1939 (alfabetização 0,79) passaria a Reichswehr (0,7). Na tela, aparece como "sem tradição
registrada".
A formação dos oficiais segue a regra acima. Com a chave `officer_school`, vira decisão do
orçamento militar (FN6, abaixo).

#### Escola de estado-maior (FN6), atrás da chave `officer_school`, desligada

Decisão do dono em 2026-12-03 ("recomendadas"): a formação de oficiais vira decisão de orçamento,
depois das fases 5 e 6. Código em `war::fight::doctrine_month` e no passo 5 do sistema das forças;
valores em `data/military/rules.ron`, `command.school` (VALORES DE PROJETO).

- **A alavanca** (`GameCommand::SetOfficerSchool`, Governo → Forças, "Escola de estado-maior"):
  - **Regra histórica**, como hoje: uma turma de 1/25 do corpo por ano, sem custo;
  - **Fixado pelo governo**: uma parte do orçamento militar, em passos de 1 %.
- **O custo:** a escola compra serviços (instrutores e cursos) com a parte dela do orçamento
  militar da semana, antes do resto das forças. O que sobra paga as necessidades, as encomendas,
  a composição e a modernização.
- **O ritmo:**
  - a turma do ano sai na proporção da parte sobre a referência (`reference`, 2 %): 2 % mantém
    o ritmo da regra; 4 %, o dobro;
  - o máximo é `max_speed` (3×), a partir de 6 %. A Reichswehr punha todo oficial num curso de
    estado-maior (Corum, 1992): é o teto de quem paga caro;
  - com 0 %, nenhuma turma nova: o corpo fica como está.
- **O que a turma aprende** não muda: a doutrina nova quando `armored_warfare` chega ao estágio
  industrial, a tradição até lá. Pagar a escola não ensina a doutrina antes da pesquisa: só
  espalha mais depressa o que a escola ensina.
- **Sem tradição registrada:** o exército que paga a escola funda uma. O corpo parte do que tinha
  (metade da alfabetização da metrópole) e passa a andar uma turma por ano para o que a escola
  ensina. A tela deixa de mostrar "sem tradição registrada".
- **Teste** (`tests/war_officer_school.rs`), com a França ensinando a doutrina nova desde 1925:
  - `off_the_share_does_nothing`;
  - `the_school_buys_services_from_the_budget`;
  - `the_share_sets_the_pace`. O ganho de 1925 a fevereiro de 1927 (três turmas) é:
    - 0,092 pela regra e com 2 %;
    - 0,254 com 6 % e com 20 % (o teto);
    - zero com 0 %;
  - `an_army_without_a_tradition_founds_a_school`: a Polônia funda a escola a partir do corpo que
    tinha.
- **Na tela** (print 435; `tests/officer_school_layout.rs`): a alavanca, a parte, o custo por
  semana (4 % da França em 1925: US$ 7,5 milhões) e o ritmo da turma.
- **Hash:** desligada, o de 10 anos é igual ao do main.
- **Lacunas:**
  - a escola não para na guerra nem na mobilização;
  - a IA não usa a alavanca (segue a regra);
  - o custo não depende do tamanho do corpo, só do orçamento.

**Leitura para a tela:** `war::army::army_reading(world, mil, politics, país, dia)` devolve a
geração, a prontidão termo a termo, as entradas, se há tradição, a experiência e os limiares.

**Conferência de 1939–41** (`war_land::generation_check_1939_to_1941`, ignorado, rodado no
slot: o jogo de 1925 com `war` ligada e nenhuma guerra lutada):

| | oficiais | treino | rádio | motorização | total | geração | `armored_warfare` |
|---|---|---|---|---|---|---|---|
| Alemanha, set/1939 | 0,70 | 1 | 0 | 0 | 445 | 2ª | Ciência |
| Alemanha, mai/1940 | 0,70 | 1 | 0,02 | 0 | 447 | 2ª | Ciência |
| Alemanha, jun/1941 | 0,70 | 1 | 0,13 | 0 | 457 | 2ª | Protótipo |
| França, mai/1940 | 0,20 | 1 | 0 | 0 | 270 | 2ª | Desconhecida |
| URSS, jun/1941 | 0,35 | 1 | 0,04 | 0 | 326 | 2ª | Ciência |
| Polônia, set/1939 (sem tradição) | 0,39 | 1 | 0 | 0 | 337 | 2ª | Desconhecida |

A ordem sai certa: Alemanha, Polônia, URSS, França. Ninguém chega à terceira geração (650), e o
limiar não baixa. O que falta não é do mesmo tipo:
- **Motorização: feita depois desta tabela, pela regra histórica de composição (#235).** Esta
  tabela é de antes. Medido sobre o main `803bf72` (`composition_check_1939_and_1944`), os homens
  de terra sobre rodas e em lagarta são:
  - em 1939: 15 a 20% e 5 a 10% (Alemanha 16,5% e 5,5%; EUA 19,7% e 10%), contra 0% sem a regra;
  - em 1944: 19 a 30% sobre rodas.
  - A fonte da seção "Composição das forças" dá 13 a 26%.
- **A Alemanha de 1939 tem 94.541 homens de terra**, o teto de Versalhes. A lei de conscrição de
  1935 não muda no jogo. É dependência da política (a lei sob pressão ou decisão) e dos tratados
  (a denúncia de Versalhes), não da encomenda.
- **Ritmo da pesquisa de guerra blindada (equilíbrio, para a fila de calibração).** No jogo a
  Alemanha está em Ciência em 1939; na história a técnica estava industrial em 1936. A pesquisa
  militar não responde a verba nem a ameaça: sem foco do jogador, a ciência nova vai para a
  tecnologia aberta mais barata, e os protótipos dividem o esforço por igual. É entrada para a
  IA estratégica da fase 6 (pesquisar o que a ameaça pede).
- **Rádio lento (equilíbrio, para a fila de calibração).** A troca de geração do equipamento leva
  a Alemanha a 0,13 em 1941.

Os casos de `front_pace` seguem ignorados com esse motivo.

**O que a tela mostra.** `army_reading` diz, por termo, o que o segura (`war::army::Hold`):
- a escola sem a doutrina, com o estágio da pesquisa;
- sem tradição registrada;
- treino incompleto;
- nenhuma formação em geração nova;
- nenhuma formação motorizada;
- sem experiência de guerra;
- troca de regime, com os anos que faltam.

**Lacuna anotada.** Os expurgos soviéticos de 1937–38 e os comissários não entram: não houve
troca de forma de governo, e o jogo não tem evento de expurgo. Se a União Soviética chegar a 1941
melhor que a real, é dependência anotada, não meta.

**Casos de conferência** (`tests/front_pace.rs`, com a fonte em cada teste):

| caso | história | faixa | modelo |
|---|---|---|---|
| frente ocidental, 1916 (Somme) | ~10 km em 20 semanas | abaixo de 2 km/semana | 1,3 |
| a mesma frente antes das trincheiras | guerra de movimento de 1914 | ao menos o dobro | ok |
| Polônia, 1920 | ~600 km em 6 semanas | 40 a 150 km/semana | 1ª semana: 26 (a maioria a pé); falta 4 (cavalaria no segmento: 46) |
| Polônia, 1920, da 2ª semana em diante (perseguição) | o mesmo | 40 a 150 km/semana | 40, a marcha a pé |
| Polônia, 1939 | Varsóvia em ~8 dias | 60 a 200 km/semana | 56 (a maioria a pé); falta 4 |
| França, 1940 | Sedan ao Canal em ~7 dias | 100 a 300 km/semana | 35 (a maioria a pé); falta 4 |
| Hungria, 1925, contra a Tchecoslováquia com ~4× o fogo | 1919: meses contra um exército de massa; a perseguição final, ~100 km em 10 dias | 9/10 do povo tomados em 3 a 8 semanas | 4 semanas |

Os casos ignorados ficam marcados com o que lhes falta; a faixa não foi afrouxada.

### Custo de CPU

Decisão 6: a guerra mundial de 1939, com todos os segmentos ativos, abaixo de 15 % do tick. A
fatia mede com uma guerra de teste de cinco grandes países, porque a IA não declara
(`war_support::a_great_war_costs_under_a_seventh_of_the_tick`, ignorado, rodado no slot).

Na medida de 2026-11-18, um ano de guerra opôs Alemanha, Itália, Hungria e União Soviética a
França, Reino Unido, Polônia, Tchecoslováquia e Iugoslávia. Ninguém pediu paz: os limiares
foram zerados para a guerra durar o ano. O sistema de forças gastou 92,6 ms de 6.225 ms nos
sistemas, **1,5 % do tick**, com 53 regiões ocupadas no fim e 25 segmentos na última semana.
Isso inclui o combate, o apoio, a ocupação e a devastação.

Uma primeira medida deu 0,8 %, mas a Alemanha desistiu da guerra nas primeiras semanas, abaixo
da paz, e o ano correu quase todo em paz.

Na medida de 2026-11-18, com a densidade e o entrincheiramento, a guerra de nove países durou o
ano inteiro (`front_pace::a_great_war_costs_under_a_seventh_of_the_tick`, ignorado, rodado no
slot). O sistema de forças gastou 82,3 ms de 5.854 ms, **1,4 % do tick**. No fim havia 56
regiões ocupadas e uma frente de 18 segmentos, toda entrincheirada.

### Decidido pelo dono (G1–G6, 2026-11-18)

| # | Decisão | O que o dono disse |
|---|---|---|
| G1 | só terra nesta fatia; mar e ar na C2 | "A terrestre é a mais importante, mar e ar podem vir depois." |
| G2 | objetivo e postura por frente; formações pela regra aberta | "Em segundo momento podemos ir pensando em táticas melhores": o desenho fica aberto a mais comando (formações por frente, eixo, reserva) |
| G3 | o território ocupado produz e paga ao ocupante, com três acréscimos: a parcela calibrada pela vida real, a devastação e a guarnição | abaixo, "Ocupação" |
| G4 | **mudou:** a rendição e a paz são decididas pelo apoio à guerra, não pela exaustão | "um país pode estar exausto e ainda batalhar, ou pode nem ter cansado e desistir; a medida é apoio de guerra, como a Alemanha na Primeira Guerra e os Estados Unidos no Vietnã" |
| G5 | a IA defende e contra-ataca com 1,5 vez o poder; **pede paz quando não tem mais apoio à guerra** | — |
| G6 | proclamação e guerra entre dois países; **se a colônia perder, a metrópole reconquista** | — |

### Apoio à guerra (G4; o dono decidiu A1–A3 na recomendada, 2026-11-18)

Um número por país em guerra, de 0 a 1.000 por mil, feito do apoio de cada **grupo de interesse**
(`politics`), pesado pela influência do grupo (`clout`). É o que a tela da guerra mostra em
primeiro lugar, termo a termo e grupo a grupo.

**Ponto de partida, na declaração** (dados, valores de desenho):
- atacado: 800 (o efeito de união em torno da bandeira; Mueller, 1973);
- atacante com causa registrada (`casus_belli`): 600; sem causa: 400;
  - A causa é lida dos tratados a cada semana (`TreatyState::cause` de quem declarou contra algum
    país do outro lado), como a crise a lê ao abrir. Antes o apoio procurava a crise da guerra, que
    some na declaração (`crisis_decide`), e nenhuma guerra começava em 600. Teste:
    `a_cause_on_record_helps_the_declarer`.
  - **Reivindicação não é causa (desenho).** A causa nasce só de quebra de tratado (o registro
    de quebras). A reivindicação, a terra de 1925 e a minoria são motivos da IA para exigir
    (IA13), não causa. A Alemanha que exige o Sarre em 1925 o faz sem causa, e a tela da crise
    diz isso ("Sem motivo reconhecido"). Isso vale também quando a exigência é a união do alvo
    inteiro. O caminho previsto para a terra de Versalhes valer como causa são as entradas
    históricas da fase 7 (`history-rails.pt-BR.md`, "Casus belli e pressão popular"). Fazer a
    reivindicação valer como causa já é decisão do dono.
- guerra colonial: metrópole 550; o país novo começa com a mobilização do movimento.
- Cada grupo parte daí com o seu viés: o militar acima; os trabalhadores e os camponeses, que dão
  os soldados, abaixo; os negócios conforme a sua parte na indústria de guerra.

**O que puxa para baixo, toda semana:**
- **baixas:** pelo logaritmo dos mortos acumulados sobre a população; o apoio cai com o log das
  baixas acumuladas (Mueller, 1973; Coreia e Vietnã), e mais quando a taxa de baixas sobe
  (Gartner e Segura, 1998);
- **duração:** um tanto por ano de guerra;
- **privação civil:** a parte das necessidades básicas dos pops que não é atendida (comida,
  aquecimento) e a alta de preços; o inverno do nabo de 1916–17 e as greves de 1918 na Alemanha
  (Offer, 1989);
- **território:** a parcela da própria população sob ocupação (depois do primeiro efeito de união);
- **resultado:** a frente que recua tira apoio, a que avança devolve; a expectativa de vitória pesa
  mais que o número de mortos (Gelpi, Feaver e Reifler, 2009).

**O que puxa para cima:** vitórias (a frente avança, o inimigo perde território), o fim da
privação, e uma exigência menor na mesa.

**Regime e censura:** o efeito `censorship` da lei de imprensa e o `franchise` mudam a
sensibilidade. Com censura, o apoio cai mais devagar, mas a queda abaixo do limiar de colapso faz
crescer o movimento `regime_change` (fase 3d); é a queda súbita da Rússia de 1917 e da Alemanha de
1918. Com eleições livres, cai mais depressa e o governo sente antes (Reiter e Stam, 2002).

**Decisão:**
- abaixo de 300 por mil (limiar de paz), o governo da IA pede paz, oferecendo parte da exigência;
- abaixo de 100 (colapso), a rendição: aceita a exigência inteira;
- o jogador vê o apoio e decide. Com o apoio abaixo do limiar de paz, continuar custa
  legitimidade e faz crescer o movimento contra a guerra. **Recomendado:** no colapso, a
  rendição é forçada também para o jogador, como a Alemanha em novembro de 1918.
  **Alternativa:** o jogador nunca é forçado; só paga legitimidade e movimento.

**A rendição passa pela política** (orquestrador, 2026-11-18), como em novembro de 1918:
- Abaixo do colapso corre uma contagem (`revolution_weeks`: 6, o tempo entre o pedido de
  armistício de Ludendorff e a abdicação).
- Esgotada a contagem, o governo cai. A forma de governo seguinte vem de `revolution` em
  `data/military/war.ron`:
  - monarquias → `parliamentary_republic`;
  - `one_party_state` → `military_dictatorship`;
  - repúblicas parlamentares e presidenciais, e a monarquia parlamentar: só o gabinete cai
    (os EUA em 1968, a França em 1940).
- Uma forma nova entra em vigor como obra do movimento `regime_change`, no registro de trocas
  de lei. O tratado lê ali uma troca de regime e corta a reputação de segurança (P3): o
  governo novo pode não honrar o que o anterior honrava.
- O governo que vem pede a paz. O país atacado propõe na mesa a exigência inteira. O que
  declarou desiste da guerra, que acaba como começou.
- Quando só o gabinete cai, não há corte de reputação.
- A3 é dado: com `player_forced: false`, a contagem não corre para o país do jogador.

**O país tomado** (o caso da tela, #218): sem esta regra, uma guerra ficava aberta para sempre
com o país inteiro ocupado e sem frente.
- O governo cai na hora, pelo mesmo caminho do colapso, quando o inimigo controla 90 % da
  população metropolitana (`overrun`), ou metade dela com a capital tomada
  (`capital_overrun`).
- A capital é o estado metropolitano de centro mais próximo de `capital_lon_lat`.
- Exceções: um aliado que ainda luta no mesmo lado, ou uma colônia que o inimigo não tomou,
  mantém a guerra.
- Referência: a Hungria de Kun, em agosto de 1919, com o exército romeno em Budapeste.

**O que a fase 3d ainda não dá:** o movimento `regime_change` anda só uma vez por ano e não
impõe lei ao jogador. Por isso a revolução de guerra roda no passo semanal da guerra. Um
indicador `war_support` para as causas dos movimentos fica para quando um movimento contra a
guerra entrar.

**Casos de conferência** (testes de `war::support`, com os valores de `war.ron`):
1. **Alemanha, 1914–1918.** Cerca de 2 milhões de mortos em 67 milhões, quatro anos de guerra,
   a fome do bloqueio (35 % das necessidades básicas perdidas) e a frente recuando 5 km por
   semana depois de Amiens. Nenhum território alemão ocupado. O alvo fica abaixo do colapso:
   o país cede por dentro. Sem a fome e o recuo, os mesmos mortos e anos o deixam acima da paz.
2. **Estados Unidos no Vietnã.** 58 mil mortos em 200 milhões, nenhuma derrota e nenhum
   território perdido. O apoio fica acima de 300 aos três anos e abaixo aos seis, sem chegar
   ao colapso: o país pede paz sem derrota militar.

### Ocupação: o que se extrai, a devastação e a guarnição (G3; o dono decidiu O1–O3 na recomendada, 2026-11-18)

**(a) O que o ocupante extrai.** A França ocupada pagou "custos de ocupação" de 400 milhões de
francos por dia a partir de agosto de 1940, 300 milhões a partir de maio de 1941 e 500 milhões a
partir de novembro de 1942, além de requisições e do trabalho forçado (o STO mandou cerca de 650
mil trabalhadores à Alemanha). Somado, o que a Alemanha tirou chegou perto de um terço da renda
nacional francesa em 1943, e a produção industrial francesa caiu a cerca de metade da de 1938 em
1944 (Milward, 1970; Occhino, Oosterlinck e White, 2008).
- **Recomendado:** o ocupante leva uma parcela do PIB do território ocupado, que sobe com o tempo
  de ocupação de 20 % no primeiro ano até um teto de 33 % (dados), vezes a eficiência da guarnição
  (c); a produção do ocupado cai pela devastação (b), pelos homens tirados e pela resistência. O
  "50 %" do desenho anterior fica acima do caso francês.
- **Alternativa:** parcela fixa (simples, sem curva no tempo).

**(b) Devastação.** O combate que passa por um estado destrói capital, infraestrutura e gente, e o
estado produz menos depois. A União Soviética perdeu cerca de um quarto do capital reprodutível
na Segunda Guerra, e a Polônia mais de um terço da riqueza nacional (Harrison, 1998).
- **Recomendado:** cada semana de combate num segmento destrói uma parcela dos níveis de edifício
  e do transporte dos dois estados do segmento, proporcional à intensidade (o fogo dos dois lados),
  com teto, e mata civis por idade, mais nas cidades; a fila de obras reconstrói. É gradual, como
  a frente que demora.
- **Alternativa:** um golpe único quando o controle muda.
- **A terra arrasada** (destruir ao recuar, como a União Soviética em 1941): seção "Terra
  arrasada", abaixo.

**(c) Guarnição e polícia militar.** O ocupante precisa de tropa no território para manter o
controle. A referência é Quinlivan (1995): cerca de 20 homens de segurança por mil habitantes para
uma população hostil, de 2 a 4 para uma calma. A Alemanha mantinha cerca de 100 mil homens na
França em 1941, para uns 40 milhões, algo como 2,5 por mil.
- **Recomendado:** a exigência de guarnição de cada estado ocupado é de 2 por mil da população,
  subindo até 20 por mil com a resistência (o movimento no estado). O ocupante destaca
  formações de terra (o tipo `garrison` existe no catálogo) e paga homens e manutenção. Com
  guarnição abaixo da exigência, a parcela extraída cai na mesma proporção e a resistência cresce;
  com falta grande, nascem guerrilhas (`irregular`), numa fatia depois.
- **Alternativa:** um custo fixo de guarnição, sem exigência nem consequência.

**No rascunho (código):**
- **Guarnição (item 16, feito):** as formações `garrison` do ocupante, as coloniais à parte, ficam
  de guarnição primeiro, com o seu próprio fogo (`occupation::garrisons`, `fight::posts`). Só o
  que elas não cobrem sai do exército de campo, até metade dele (`garrison_cap`) como antes, e o
  fogo desse exército sai na mesma proporção. Os homens de guarnição não lutam na frente.
  - **A IA encomenda guarnições** (`occupation::garrison_order`). Um ocupante sem jogador, com
    regiões ocupadas há `garrison_order_weeks` (4) e a guarnição da semana anterior abaixo da
    necessidade, encomenda pela fila A2 um elemento de `garrison` (mil homens) para cada mil que
    faltam. Não encomenda de novo enquanto houver uma aberta, e o pagamento sai do teto militar.
    **Valores de desenho:** as 4 semanas e o um por um.
  - **Quando o teto não cobre a encomenda,** ela fica parada (com as semanas paradas contadas,
    como toda encomenda), e a falta continua saindo do exército de campo até `garrison_cap`, como
    antes. Exemplo (`war_support::garrison_formations_and_the_ais_order`):
    - A Hungria declara à Tchecoslováquia e perde terra para ela e os aliados.
    - Com o teto de campo cortado a 1% dos homens (`garrison_cap` 10), a Tchecoslováquia guarda 2,5%
      da guarnição necessária (63.426 homens em 4 regiões). A IA encomendou 15 elementos, nenhum
      entregue até julho de 1925.
    - Com 60 mil homens em formações de guarnição desde o começo, ela mantém a guarnição inteira
      (10.569 homens necessários: a resistência sobe menos com a guarnição cheia) e não encomenda.
  - **Conferência, medida e não alvo:** a regra pede 2 por mil numa população calma, 80 mil homens
    para os ~40 milhões da França. A Alemanha tinha cerca de 100 mil homens em toda a zona alemã da
    França em dezembro de 1941. A fonte é a Wikipédia ("German military administration in
    occupied France"), que cita uma monografia do Connecticut College que não abriu: **sem página
    verificada.**
  - **Guarnição colonial de 1925 à parte:** as formações `garrison` coloniais seguem na colônia e
    não servem às ocupações. A ligação com a guerra colonial (forças locais, guarnição faltante:
    GC6 a GC8, abertas com o dono) fica para lá.
  - **Por frente, com comando do jogador (G2):** as guarnições servem a todas as ocupações do
    país, pela necessidade de cada uma. Mandar formações a uma frente é dependência das frentes
    como objeto de comando.
  - **Tela:** por ocupante, a guarnição necessária, a mantida por formações de guarnição e a tirada
    do exército de campo, e a encomenda de guarnição aberta. Vem do que o tick já calcula
    (`occupation::garrison_need`, `fight::posts`, a fila de encomendas), sem campo novo no save.
- **Extração:** vai do tesouro do dono para o do ocupante. É a parcela do PIB do ano anterior
  pela parte da renda do país na região, de 20 % a 33 % em três anos, vezes a guarnição mantida.
- **Resistência:** cresce com o que se leva e com a guarnição que falta, e cai devagar com a
  guarnição cheia.
- **Devastação:** cada semana de combate tira até 0,4 % dos níveis de edifício dos dois estados
  do segmento, pelo peso das baixas, com teto de 40 %, e mata civis. O transporte entra quando
  a infraestrutura tiver estado por região.

**Dado novo:** nenhum arquivo de fonte além destas referências; as parcelas, as taxas e as
exigências são valores de desenho em `data/military/war.ron`, com as fontes no comentário.

Fontes: Mueller, J. (1973), *War, Presidents and Public Opinion*; Gartner, S. e Segura, G. (1998),
"War, Casualties, and Public Opinion", *Journal of Conflict Resolution* 42(3); Gelpi, C., Feaver,
P. e Reifler, J. (2009), *Paying the Human Costs of War*; Reiter, D. e Stam, A. (2002), *Democracies
at War*; Offer, A. (1989), *The First World War: An Agrarian Interpretation*; Milward, A. (1970),
*The New Order and the French Economy*; Occhino, F., Oosterlinck, K. e White, E. (2008), "How Much
Can a Victor Force the Vanquished to Pay?", *Journal of Economic History* 68(1); Harrison, M.
(1998), *The Economics of World War II*; Quinlivan, J. (1995), "Force Requirements in Stability
Operations", *Parameters* 25(4).

#### Obras em terra ocupada (atrás de `occupied_works`, desligada)

Achado da terra arrasada (#360): a construção não conhecia o controle. O dono seguia investindo e
reconstruindo na região que o inimigo ocupa, e isso valia também para a devastação do combate. O
orquestrador decidiu OC1 a OC4 nas recomendadas (2026-11-24), como padrão de correção; o dono foi
informado. Código em `econ::construction` (`held`, `stopped`), no investimento mensal
(`econ::monthly::Investment`), nas obras públicas (`econ::public::public_works`) e na entrega da
fila (`econ::week`). Sem estado novo e sem save novo: tudo sai do controle da semana
(`Fighting::controller`).

| Peça | Como é na vida real | No jogo | Muda a simulação? |
|---|---|---|---|
| O dono (OC1) | não constrói na terra que perdeu; a obra fica embargada | nenhuma obra nova numa região que o dono não controla: privada, pública, firma do Estado, pedido do governo (D8) ou fundo de fora. As obras já na fila ficam paradas, sem pedir nem receber pontos, com o que já tinham, e voltam a andar quando a região volta | só com a regra |
| O dinheiro (OC2) | o capital procura onde pode | o fundo escolhe entre as regiões que o dono controla, pela regra de sempre; o que não acha onde pôr fica no fundo | sim |
| O ocupante (OC3) | constrói o que decide (obras de guerra) | nada nesta fatia; construir em terra ocupada fica como decisão futura do jogador (Agendas) e da IA (fase 6) | — |
| Fechar (OC4) | a fábrica que perde fecha | pela regra de sempre, também na região ocupada | — |

**Medido** (`war_occupied_works::the_owner_does_not_build_on_land_it_does_not_hold`, com a
devastação do combate do `main`; a terra arrasada fica para quando o #360 entrar): a Polônia,
jogada, declara à Tchecoslováquia e perde uma das 16 regiões (602) na primeira semana de combate.

| | jun/1925 | set | dez | mar/1926 |
|---|---|---|---|---|
| níveis na região perdida, sem a regra | 239 | 247 | 247 | 251 |
| níveis na região perdida, com a regra | 239 | 240 | 241 | 242 |
| níveis nas regiões mantidas, sem / com | 9.362 / 9.362 | 9.470 / 9.471 | 9.489 / 9.491 | 9.521 / 9.523 |
| obras na fila da região perdida, sem / com | 16 / 16 | 11 / 16 | 13 / 16 | 14 / 16 |
| obras na fila das regiões mantidas, sem / com | 266 / 266 | 193 / 198 | 238 / 243 | 265 / 269 |
| fundo de investimento (bi), sem / com | 9,99 / 10,03 | 9,67 / 9,78 | 9,67 / 9,79 | 9,69 / 9,82 |

- Com a regra, as 16 obras da região perdida esperam inteiras. Os 3 níveis a mais na região são
  autônomos urbanos (`informal_trade`, da mão de obra, não do investimento); uma fábrica de armas
  com prejuízo fechou (OC4).
- O total investido **não** é igual: com a regra, o fundo põe um pouco mais nas regiões mantidas
  (2 níveis e 4 obras a mais) e guarda o resto. Em março de 1926 o fundo tem 1,3 % a mais: o
  dinheiro não se perde, mas o fundo não acha nas outras regiões, dentro do teto de obras por mês e
  do retorno mínimo, onde pôr tudo o que iria à região perdida.
- Na Hungria ocupada inteira (HUN×CZE), não sobra região: o fundo só acumula (3,98 contra 2,89 bi
  em dezembro de 1925).

**Tela:** a obra da fila numa região que o dono não controla mostra "parada: território ocupado"
(`econ::construction::held(world, região)` falso, com a regra ligada).

#### O ocupante constrói ferrovia e estrada (OC1 do dono, 2026-12-02; atrás de `occupier_works`, desligada)

O dono decidiu na recomendada (2026-12-02) o que a tabela acima deixava para depois (o ocupante,
OC3 do orquestrador): o ocupante constrói **só ferrovia e estrada** (`railway`, `road_transport`)
na terra que controla, pagas por ele; na paz, o que ficou pronto fica com quem fica com a terra.
Precisa de `occupied_works` ligada. Código em `econ::occupier`, na espera da fila
(`econ::construction::Waiting`, `holders`), no investimento mensal e no pedido do jogador
(`econ::monthly`). Sem estado novo e sem save novo.

| Peça | No jogo |
|---|---|
| Fila e dinheiro | a obra entra na fila **do ocupante**, pública, e recebe os pontos de construção do mercado dele; o tesouro dele paga |
| Espera | com a regra, uma obra anda enquanto o mercado da fila controla a região: o dono em casa, o ocupante na terra que segura. Para a obra em casa é o mesmo teste de antes (`held`) |
| IA | uma vez por mês, depois das obras de casa, a mesma regra de infraestrutura de casa (`public::public_works`): onde falta transporte (o da região, quando ele se compra estado a estado; senão o preço do mercado do dono acima de 1,1 vez o base) e onde há gente e pouco do prédio. Do tesouro acima da reserva, menos o que a fila pública já prometeu |
| Teto | 50 obras por mês por ocupante, um quarto das obras públicas que um país começa (`MAX_PUBLIC_BUILDS`): **valor de desenho** |
| Jogador | o `AddWork` de sempre aceita uma região estrangeira que o país controla, só para ferrovia e estrada; sem comando novo. Outro prédio, ou região que ele não controla, cai como antes |
| Nível pronto | entra no prédio da região, como qualquer nível: é da terra. Na paz, fica com quem fica com a região (devolvida ou cedida) |
| Obra inacabada na paz | quando a guerra entre o ocupante e o dono acaba e a região não está com o ocupante, a obra sai da fila dele e o que foi pago se perde. Alternativa para a calibração: o dono herda a obra com os pontos já feitos |

**Medido** (`occupier_works`, o caso do `war_occupied_works`): a Polônia declara à
Tchecoslováquia, e a Romênia, aliada dela, ocupa a região 602 em 10 de abril de 1925.
- Desligada, o pedido de ferrovia da Romênia na 602 cai e nada entra na fila dela.
- Ligada, a ferrovia (47.771 pontos) entra na fila romena e a escola pedida junto cai. A Romênia
  compra cerca de metade dos pontos que a fila pede, e a fila anda em ordem; posta na frente
  (como a ordem de obras do governo, D8, poria), a ferrovia fica pronta em 11 de outubro de 1925,
  na região que segue polonesa, com um nível a mais.
- Na paz (guerra e controle apagados no teste), a obra inacabada sai da fila romena.
- A regra do mês não pôs obra na 602 em seis meses: o transporte da região é todo comprado (100 %
  da demanda) e o preço no mercado polonês fica entre 1,08 e 1,01 vez o base, abaixo de 1,1. Pela
  regra, o ocupante só constrói onde falta transporte.

**Pendência:** o transporte da região ocupada ainda não alimenta o suprimento da frente (hoje o
suprimento lê só a munição comprada, `fight.rs`). O ganho do ocupante nesta fatia é econômico (o que
a ocupação tira e a terra, se ficar com ele). Ligar ferrovia ao suprimento fica para outra fatia.

**Exemplo histórico:** a troca de bitola das ferrovias soviéticas pela Reichsbahn em 1941 não
entra: sem fonte com página.

**Tela** (interface 2): na tela de obras, a região ocupada aparece entre as que aceitam ferrovia e
estrada, e a obra do ocupante na fila mostra "na terra ocupada"; parada quando ele perde a região.
A linha "parada" da tela já lê o controle pelo mercado da fila (`works_view`).

#### Terra arrasada (atrás de `scorched_earth`, desligada)

Desenho do orquestrador (2026-11-24), save 48. O dono decidiu TE1 a TE5 nas recomendadas
(2026-11-28), e cada uma fica como dado, reversível. Código em
`war/scorch.rs` e no passo de conduta da guerra (`fight::conduct_week`); regra em
`data/military/war.ron`, `occupation.scorched`.

| Peça | Como é na vida real | No jogo | Muda a simulação? |
|---|---|---|---|
| A ordem | um governo manda destruir o que o inimigo vai tomar; ordem rara e sem volta | o jogador dá e retira nas Agendas (`SetScorchedEarth { tag, enemy, on }`), em dois passos e com ponto de restauração; vale contra o inimigo e todo o lado dele na guerra. A IA não dá (fase 6) | só com a regra ligada |
| Quando queima (TE1 a) | nos últimos dias antes da retirada; o que cai de surpresa queima pouco | na semana em que a região passa ao outro lado, um golpe só, com a parcela pelas semanas em que a região esteve em luta: `cap` (500 por mil) vezes semanas / `full_weeks` (4). **Valores de desenho**, sem fonte | sim |
| O que queima (TE2 a) | as fábricas, as minas e a energia primeiro (a represa do Dnieper em 1941) | os grupos `military_industry`, `heavy_industry`, `energy`, `extraction`, `light_industry`, `infrastructure`, nessa ordem, o maior edifício primeiro; depois o resto. **Dependência:** não há estoque de comida por região para queimar | sim |
| Terra ocupada (TE4 a) | o ocupante também arrasa ao recuar (Alemanha, 1943) | a mesma ordem vale para a terra que o país ocupa e perde | sim |
| Preço político (TE5 a) | — | nenhum nesta fatia; o custo é a terra devastada que volta | — |
| Evacuar em vez de destruir (TE3 a) | a URSS levou fábricas ao interior em 1941, sem plano prévio, com custo enorme de transporte e construção, e elas reabriram sem operários, energia nem insumos (Harrison, 1992, pp. 7 e 16–17) | fatia separada, depois desta | — |

**Medido** (`war_scorch::what_falls_burns_with_the_order`: a Hungria, jogada, declara à
Tchecoslováquia e dá a ordem; regra de colapso desligada para a guerra seguir):
- até junho de 1925 caem 7 regiões húngaras, a Tchecoslováquia e os aliados; queimam 524 níveis,
  12,5 % a 25 % de cada região (uma a duas semanas de luta antes da queda);
- em junho, as 7 regiões têm 2.874 níveis com a ordem e 3.139 sem ela (a regra desligada dá o
  mesmo que sem a ordem);
- a extração do ocupante é uma parcela do PIB do ano anterior: não muda em 1925 e cai um terço em
  1926 (85 contra 126 milhões por semana em março).

**Achado (não é desta fatia):** a construção não conhece o controle. O dono segue investindo e
reconstruindo na terra que o inimigo ocupa: dos 524 níveis queimados, a diferença é de 265 em junho
e de 128 em março de 1926. Vale também para a devastação do combate. Fica para quem tem a
construção, com a pergunta de quem investe na terra ocupada.

**Contexto, sem número no dado:** 1.523 empresas evacuadas na URSS em 1941–42 (ensaio da MSU,
**sem página**; a fonte primária é Lieberman, *Soviet Studies* 35(1), 1983, não aberta); 28 mil
vilarejos queimados no recuo alemão da Ucrânia em 1943 (**sem fonte com página**); o decreto Nero
de 19 de março de 1945, cumprido em parte (texto no GHDI, **sem página verificada**).

**Tela (esboço, para o thread da interface).** A ordem é rara e sem volta (regra do dono): quem dá
e quem retira é a Agenda, não a janela da Guerra.
- **Agendas → Decisões → "Terra arrasada contra {inimigo}…"**: as regiões do país em luta com o
  inimigo, cada uma com os níveis de edifício, a parcela do PIB e as semanas de luta; a parcela que
  queimaria se caísse esta semana; "Dar a ordem" em dois passos, com ponto de restauração (motivo
  "terra arrasada"); com a ordem dada, "Retirar a ordem" pela mesma entrada.
- **Janela "Guerra", na frente:** só leitura — "Terra arrasada: ordem dada / sem ordem", as
  regiões em risco e o que já queimou (`ScorchState::burned`: região, níveis, parcela, para quem
  caiu).
- Campos: `world.war.scorch.orders` (país, inimigo), `threatened` (região, semanas),
  `burned: Vec<Burn { region, by, to, levels, share, day }>`; regra em
  `occupation.scorched` (`cap`, `full_weeks`, `first`).

#### Movimento contra a guerra (atrás de `anti_war`, desligada)

Desenho do orquestrador (2026-11-24), save 49. O dono decidiu AW1 a AW6 nas recomendadas
(2026-11-28), cada uma como dado. Código em `war/antiwar.rs`, no passo
da guerra (`fight::fight_week`), no apoio (`support::support_week`), na mão de obra
(`econ::monthly::on_strike`) e no espelho da política (`polity::system`, meta `Peace`); dados em
`data/politics/movements.ron` (`anti_war`) e `data/military/war.ron` (`anti_war`). Desligada, o
movimento sai do catálogo e o jogo é o da `main`.

| Peça | Como é na vida real | No jogo | Muda a simulação? |
|---|---|---|---|
| Quem entra (AW1 a) | quem fabrica as armas e quem luta: a greve de janeiro de 1918 começou nas fábricas de munição e metal de Berlim, cerca de 400 mil operários (GHDI, "The Strikes of January 1918", p. 1); os motins franceses de 1917 tocaram 49 das 113 divisões de infantaria (Pedroncini, 1967, **sem página**) | o movimento `anti_war` recruta trabalhadores e operários (inteiros), camponeses e assalariados rurais (60 %), soldados (80 %), escriturários e profissionais (30 %); a causa é o cansaço da guerra dos recrutas, 1000 menos o apoio à guerra (G4) dos grupos de interesse deles, ao menos 600, só em guerra | só com a regra |
| Ritmo (AW2 a) | a guerra cansa por semanas e meses | anda toda semana de guerra: `growth` (300 por mil ao ano, **valor de desenho**) vezes a pressão, um 52 avos por semana; em paz, cai pela meia-vida `persistence` (5 anos, **valor de desenho**), também por semana | sim |
| Legitimidade (AW3 a) | o governo que não responde perde apoio | a mobilização do movimento entra na legitimidade pela regra dos movimentos, que é anual (1º de janeiro): pesa só se o janeiro cai na guerra | sim, devagar |
| Greve (AW3 a) | parar a indústria de guerra | `strike` (300 por mil, **valor de desenho**) dos operários que apoiam o movimento param: o staffing dos edifícios `military_industry` da metrópole cai nessa parte, na mão de obra mensal. **Conservação:** os grevistas ficam na população, empregados, e consomem (teste `a_strike_stops_the_war_industry_and_keeps_the_people`) | sim |
| Motim (AW3 a) | recusar o ataque, como a França de 1917 | `mutiny` (200 por mil, **valor de desenho**) dos soldados que apoiam o movimento não combatem: o fogo do exército de terra cai nessa parte. **Conservação:** os homens ficam nas formações e na frente (teste `a_mutiny_keeps_the_men_and_cuts_the_fire`) | sim |
| O que ganha (AW4 a) | não faz lei; derruba governos | não troca lei nem força a paz por si. Com a mobilização em `collapse_mobilized` (40 por mil, **valor de desenho**, os 4 % com que um movimento move uma lei) ou mais, a contagem para a queda do governo corre abaixo do limiar de paz (300), não só abaixo do colapso (100) | sim |
| Censura e repressão (AW6) | o Estado prende os líderes e cala a imprensa: em 1918 o exército prendeu os líderes da greve e mandou muitos ao front (GHDI, p. 1) | o crescimento semanal cai pelo fator que a regra geral aplica ao empurrão de lei: a repressão inteira (nenhum grupo apoia a "lei" da paz), mais a censura vezes `censorship_weight` (1000 por mil da repressão, **valor de desenho**: a regra geral não tem lugar para a censura); com as duas somando 1000, o movimento não cresce | sim: é a resposta do jogador ao movimento além da paz |
| Memória (AW5 a) | o país que saiu cansado de uma guerra entra devagar na seguinte | o que sobrava do movimento quando a guerra começou tira `memory` (300 por mil, **valor de desenho**) dessa parte do apoio inicial | sim |

**Medido** (`war_antiwar::hungary_tires_of_its_war`: a Hungria, jogada, declara à Tchecoslováquia
sem causa; colapso por ocupação desligado para a guerra seguir). A Hungria de 1925 tem repressão e
censura altas: com AW6 o movimento cresce cerca de um quarto do que cresceria sem elas.

| | mai/1925 | jul | set | nov | jan/1926 | mar |
|---|---|---|---|---|---|---|
| apoio à guerra | 308 | 235 | 181 | 144 | 113 | 92 |
| cansaço dos recrutas | 705 | 775 | 827 | 862 | 892 | 912 |
| movimento (por mil dos recrutas), com AW6 | 1 | 6 | 12 | 19 | 28 | 37 |
| o mesmo sem AW6 (primeira medida) | 6 | 24 | 51 | 80 | — | — |
| mobilizados (por mil do povo), com AW6 | 0 | 3 | 7 | 11 | 16 | 22 |
| greve / motim (por mil), com AW6 | 0 / 0 | 1 / 0 | 3 / 1 | 5 / 3 | 8 / 4 | 10 / 5 |

- Com AW6 a mobilização não chega a 40 por mil: a contagem abre só pelo colapso, em março de 1926,
  como sem o movimento, e a guerra acaba no mesmo abril. Sem AW6, a mobilização passava de 40 em
  novembro, a contagem abria com o apoio em 144 e o governo caía em dezembro de 1925.
- A legitimidade da Hungria cai de 973 a 886 no espelho de janeiro de 1926, com a guerra em curso.
- **Dependência:** a legitimidade é anual (a regra dos movimentos), então pesa pouco numa guerra
  curta.

**Tela (esboço, para o thread da interface).** Sem comando novo.
- **Janela "Guerra", por país em guerra:** o movimento (por mil dos recrutas), o cansaço, os
  mobilizados, a greve e o motim, e a linha "a queda do governo corre abaixo de 300" quando a
  mobilização passa de 40 por mil.
- **Aba Política:** a linha do movimento como as outras, meta "Acabar com a guerra".
- Campos: `world.war.antiwar.countries: Vec<AntiWar { country, support (1/100.000), pressure,
  weariness, mobilized, strike, mutiny, memory }>`, com `per_mille()`; regra em `anti_war`
  (`strike`, `mutiny`, `collapse_mobilized`, `memory`).

### A resistência na terra ocupada (FN7, chave `occupation_resistance`, desligada)

O dono aprovou o desenho e as duas recomendações em 2026-12-03: reusar os números da guerra
colonial e mostrar o apoio só na região nesta fatia (o painel do país fica para a rodada de
interface).

**O processo real é gradual.** A resistência cresce com a duração e a dureza da ocupação:
requisições, trabalho forçado, represálias. Começa como organização (rede, imprensa clandestina),
só uma parte pega em armas, e ela some devagar.

**Antes desta fatia,** cada região ocupada tinha só a hostilidade do povo (`Occupied::resistance`,
de 0 a 1000), que cresce com o que o ocupante tira e com a guarnição que falta. A guarnição
necessária (Quinlivan) crescia com ela. Não havia apoio, gente armada nem emboscada.

**Com a chave** (`war::resistance`; números em `data/military/war.ron`, `occupation.movement`):
- **O apoio**, a parte do povo da região que apoia a resistência, segue a hostilidade. Fecha
  `growth` (13 ‰) da distância por semana enquanto está abaixo dela, e `fade` (5 ‰) enquanto
  está acima. Os dois são **valores de desenho**, sem fonte: cerca de um ano até metade da
  distância, e um movimento que dura mais do que a causa.
- **Os armados** são os homens em idade de serviço da região × `armed_share` × o apoio. A
  diferença até esse número fecha `recruit_week` por semana; quando o alvo cai, eles se desmobilizam
  na hora.
- **A guarnição necessária** soma `per_armed` homens por armado (1000 ‰, um por um, **valor de
  desenho**) à conta de Quinlivan pela hostilidade. Isso vale também para a ordem de formações de
  guarnição da IA.
- **A emboscada:** por semana, a guarnição do ocupante na região perde `ambush` por mil dos armados,
  até a guarnição que está lá.
  - Os armados perdem isso vezes a troca da guerra colonial: `exchange_base` mais
    `exchange_per_cover` × a cobertura. A cobertura é a guarnição na região sobre `hostile` por
    mil habitantes.
  - As baixas do ocupante saem do exército de terra inteiro e entram nas perdas da guerra, que o
    apoio à guerra lê.
  - Os mortos entre os armados são gente da região.
- **Números reusados:** `armed_share`, `recruit_week`, `ambush`, `exchange_base`,
  `exchange_per_cover` e `hostile` são os da guerra colonial, copiados na carga.
- **Depois da paz:** a região sai da ocupação e o estado some com ela. O que fica é a memória
  da guerra (FN8), pela ocupação.

**Medida** (`tests/war_resistance.rs`, `resistance_measure`, ignorado; Polônia × Tchecoslováquia,
um estado polonês ocupado pelo país 27, dois anos, uma linha por mês):
- **O caso do jogo:**
  - A hostilidade começa em 45 ‰ e cai até 0 em abril de 1926. A guarnição está cheia, e a calma
    (5 por semana) vence o que a extração faz crescer (20 × 200 ‰ = 4).
  - Com a chave, o apoio segue a hostilidade até 23 ‰ em outubro de 1925 e cai junto com ela; os
    armados chegam a 37.
  - Achado, regra G3 anterior a esta fatia e sem ajuste: com guarnição cheia, a hostilidade cai
    mesmo com um quinto do PIB tirado. A França ocupada mostra o contrário.
- **O caso forçado:** a hostilidade é posta em 600 ‰ no início. Não é história; serve para ver a
  emboscada funcionar.
  - O apoio sobe de 29 ‰ no primeiro mês a 382 ‰ em dois anos, e os armados de 9 a 685.
  - O ocupante perde de 1 a 4 homens por mês na emboscada (181 no total), e os armados de 2 a 11.

**Save 67:** campo novo `GameWorld::occupation_resistance`, vazio com a chave desligada; o hash
não muda.

**Tela:** no painel do estado ocupado, a seção "Resistência contra" o ocupante mostra o apoio do
povo, os combatentes armados e as baixas da última semana dos dois lados. Lida uma vez por mês,
com as outras cifras do estado. Teste `bf-client` `occupation_layout`, print 422.

## Mar e ar (fatia C2, desenho)

A fatia C2 traz para a guerra da fatia C o mar e o ar: `naval_step` e `air_step` (já escritos e
testados) no tick, sobre as 63 zonas marítimas do `SeaGraph` (`map-pipeline.pt-BR.md`, "Zonas
marítimas") e sobre as zonas aéreas das frentes. Mesma chave `war`; vem depois da C.

### Mar

- **Frotas por zona:** as formações de mar de cada país ficam numa zona marítima, com uma
  **missão**: controlar a zona, escoltar comboios, bloquear, ou atacar o comércio (submarinos). O
  jogador dá a missão por zona; a IA mantém as frotas nas zonas dos seus portos (C5).
- **Encontro:** numa zona com frotas dos dois lados, `naval_step` resolve a semana: canhão e
  torpedo contra a superfície, antissubmarino contra os submarinos, aviões a bordo; perdas por
  navio inteiro e avaria. A decomposição vai para a tela, como em terra.
- **Controle da zona:** quem tem mais poder de superfície na zona no fim da semana controla. O
  controle decide quem passa.
- **Bloqueio e comboio:** o trecho de uma rota (`SeaGraph::route`) que passa por zona
  controlada ou disputada pelo inimigo perde uma parcela do que leva, proporcional ao poder de
  interdição (submarino, superfície, ar de patrulha) sobre o de escolta. A perda vale para o
  suprimento da frente (`supply`, pernas marítimas) e para o comércio (por par, quando
  `trade_by_pair` estiver ligada; senão, a importação do país bloqueado cai pela mesma parcela).
- **Desembarque:** transporte com tropa sai de um porto, atravessa as zonas e desembarca num
  estado costeiro inimigo; chega com o que sobrou do passo de mar e luta em terra com o fator de
  terreno `amphibious`.
- **Casos:** o bloqueio da Alemanha de 1914–19 (importação de comida e de nitrato cortada); a
  Batalha do Atlântico (comboio contra submarino, a escolta e a patrulha aérea que viraram o jogo
  em 1943); a Normandia (desembarque sobre controle do mar e do ar).

### Ar

- **Zonas aéreas:** a zona de cada frente, e a de cada estado bombardeado.
- **Superioridade:** `air_step` disputa a zona; a superioridade de um lado é o seu poder ar-ar
  sobre a soma dos dois. Ela entra no termo "ar" do combate em terra (neutro na fatia C) e no
  passo de mar.
- **Ataque ao solo:** soma ao fogo da frente, vezes a superioridade.
- **Bombardeio estratégico:** tira níveis de edifício (fábrica, usina, ferrovia) do estado alvo,
  vezes a superioridade, e a fila de obras reconstrói (devastação, "Perdas que voltam para o
  mundo"). Mata civis por idade na pirâmide.
- **Repartição:** os aviões de cada país vão às zonas pelo peso da frente, pela mesma regra aberta
  da terra; o jogador escolhe o alvo do bombardeio estratégico (C2-S4).
- **Casos:** a Batalha da Inglaterra (superioridade sem invasão); o bombardeio da Alemanha
  (USSBS 1945: a produção alemã de armas subiu até o meio de 1944, e o golpe que contou foi no
  combustível e no transporte).

### Estado

Guardado só quando há guerra: a zona e a missão de cada frota, o controle de cada zona marítima,
e o alvo de bombardeio escolhido. A superioridade não é estado: sai da semana.

### Custo de CPU

63 zonas marítimas, poucas com dois lados ao mesmo tempo, e as zonas aéreas das frentes: o custo
fica abaixo do da terra. A meta segue a decisão 6 (a guerra mundial de 1939 abaixo de 15 % do
tick, terra, mar e ar juntos).

### Decisões para o dono

| # | Escolha | Recomendado | Alternativa |
|---|---|---|---|
| S1 | Comando no mar | missão por zona (controlar, escoltar, bloquear, atacar o comércio); as frotas se repartem pela regra | o jogador move cada frota |
| S2 | Bloqueio no comércio | perda proporcional à interdição sobre a escolta, no comércio por par e no suprimento | só no suprimento da frente |
| S3 | Guerra submarina irrestrita | o jogador escolhe; atacar navios neutros dá causa aos neutros (registro de quebras) e custa boa vontade, como em 1917 | os submarinos só atacam o inimigo |
| S4 | Alvo do bombardeio | o jogador escolhe a classe de alvo (indústria, transporte e combustível, cidades) | alvo automático pela indústria de guerra do inimigo |
| S5 | Ar | aviões repartidos pela regra entre as frentes; o jogador só escolhe o alvo estratégico | o jogador designa cada ala |

## Mar e ar mínimos (fatia C2, feito, atrás de `war`)

O recorte combinado com o orquestrador (2026-11-19). O código está em `war/sea.rs`, no ar de
`fight_week` e na rota de `colonial::route_cut`; o save é o 35 (`WarState::sea`). Tudo roda só
com uma guerra aberta: com `war` ligada e em paz, o custo é zero.

**Frotas.**
- Cada país em guerra põe a marinha numa zona, com a missão fixa "controlar".
- A **zona de saída** de um país é a zona mais presente nas rotas mais curtas dele até os portos
  dos outros países. A da Alemanha é o mar do Norte.
- Se a força de superfície do país é maior que a do inimigo principal, a frota vai à zona de
  saída do inimigo e bloqueia. Se é menor, fica na própria zona de saída, como frota em potência,
  sem buscar batalha.
- O comando do jogador (S1, missão por zona) vem na fatia seguinte. Até lá, a janela "Guerra"
  diz onde está a frota, por quê e quem ela bloqueia (`FleetLine`).

**Batalha e controle.**
- Numa zona com frotas de países em guerra entre si, o mais forte presente e os aliados dele
  enfrentam os inimigos presentes com `naval_step`.
- Saem das formações os navios afundados e a avaria dos que ficam à tona, como fração de navio.
  O navio avariado fica fora de ação, e a reposição é paga pelas compras do estaleiro.
- Controla a zona quem fica com mais poder de superfície no fim da semana.
- O combustível ainda não é seguido: o suprimento é cheio.

**Bloqueio, por par.**
- O par (B, X) fica cortado quando o caminho mais barato entre os dois é por mar
  (`Geography::by_sea`) e nenhuma rota marítima dos portos de B chega aos de X com as zonas que
  os inimigos de B controlam fechadas (`SeaGraph::reach`).
- Par por terra não fecha. Par com rota livre também não.
- A leitura é `war::fight::blockaded_pairs(world)`; o comércio fecha e reabre o par
  (`feat/embargo-war`, do thread do comércio). Para a tela, `blockaded(world)` dá (A, B).
- Os pares de quem está em guerra fecham pelo CT7 (`war_pairs`), e por isso não entram aqui.

### Combustível da esquadra (CF1, chave `fleet_fuel`, desligada)

Decisão do dono em 2026-12-02 ("recomendadas"): a esquadra gasta carvão ou óleo por semana,
comprado no mercado; sem combustível combate pior; longe dos portos gasta mais. Código em
`crates/bf-sim/src/war/fleet_fuel.rs`; valores em `data/military/peace.ron`, `fleet_fuel`
(VALORES DE PROJETO). Precisa de `forces`; a distância e o combate, de `war`.

- **Carvão ou óleo:** o combustível semanal dos navios (o `upkeep` de `units.ron`, comprado com
  o resto das necessidades das forças) passa a ser:
  - na primeira geração dos tipos a carvão (`coal_types`: encouraçado, cruzador, contratorpedeiro,
    escolta, costeiro, caça-minas, transporte), 40 % de carvão (`coal_share`), a 1,4 t de carvão
    por tonelada de óleo (`coal_per_oil`);
  - óleo no resto: os submarinos, os porta-aviões e as gerações seguintes.

  Em 1925 as esquadras de batalha britânica e americana queimavam óleo; as francesas, italianas e
  japonesas, a maior parte dos cruzadores, contratorpedeiros e mercantes ainda muito carvão.
- **Longe dos portos:** na guerra, a esquadra no seu posto gasta 25 % a mais para cada 1.000 km
  entre a zona dela e a zona mais próxima dos seus portos, colônias incluídas (`per_1000km`), até
  o triplo (`far_max`). No porto e na paz, o combustível de `units.ron`.
  - Os postos são os da última semana da guerra no mar (`SeaWar::fleets`).
  - Todos os canais contam como abertos: o mundo não guarda a data.
- **Sem combustível combate pior:** a parte do óleo e do carvão que o mercado entregou na semana
  anterior, pesada pelo óleo que cada um representa, é o `supply` da esquadra no combate naval.
  O `supply_floor` (250) já o levanta: sem nada, a esquadra combate a um quarto.
- **Nada novo no save.**

**Medida de um ano.** A Grã-Bretanha declara à Alemanha e o Japão aos EUA em março de 1925, com e
sem a chave. Saída: `target/cf1/year.txt`, de `tests/fleet_fuel.rs`, `a_year_at_sea_with_the_fuel`
(ignorado).
- **As compras da França por semana:** o óleo cai de 6.626 t para 4.596 t e entram 2.843 t de
  carvão.
- **No primeiro trimestre o mercado não dá conta:**
  - A esquadra britânica recebe 85 % do combustível e fecha o ano com 240 navios, contra 246
    sem a chave.
  - O Japão recebe 87 %. Os EUA acabam com 318 navios contra 313.
  - Do segundo trimestre em diante, todos recebem acima de 93 %.
- **A distância só pesa para os EUA:** no posto japonês os EUA gastam 1,4 vez, porque as Filipinas
  e Guam contam como portos. A Grã-Bretanha no mar do Norte e o Japão em casa gastam o normal.
- **Dependência anotada:** o carvão de 40 % vale para todos os países. Uma tabela por marinha, a
  partir das listas de navios de 1925, fica para a calibração.

### Comando da frota pelo jogador: missão por zona (desenho; perguntas ao dono)

A fatia que a janela "Guerra" promete ("vem na próxima fatia"). O dono pôs mar e ar depois da
terra, e a terra está feita. Hoje cada país põe a marinha inteira numa zona: mais forte que o
inimigo principal, ele bloqueia a zona de saída do inimigo; mais fraco, fica na própria zona de
saída. É a **regra natural**, e continua sendo o padrão de quem não dá ordem (a IA e o jogador
que não mexe).

**As missões:**

| Missão | Onde | No combate naval | No controle e no comércio |
|---|---|---|---|
| Controlar | a zona escolhida | luta com quem estiver lá em guerra | quem tem mais superfície controla a zona; os pares do inimigo que só passam por ela ficam cortados (o bloqueio de hoje) |
| Bloquear | a zona de saída de um inimigo escolhido | como controlar | é controlar na zona de saída do inimigo; é o que a regra natural faz quando é mais forte |
| Escoltar comboio | uma zona das rotas próprias | luta só se o inimigo estiver lá | a zona não fecha os pares do próprio país enquanto a escolta for ao menos tão forte quanto o inimigo presente |
| Bombardear a costa | uma zona ao lado de um estado costeiro inimigo | luta como controlar | soma fogo ao segmento de terra daquele estado, enquanto o país controlar a zona |
| Ficar no porto | a zona do próprio porto | não luta, não perde navio | não controla nada (a "frota em potência" sem risco) |
| Atacar o comércio (submarinos) | uma zona de rotas inimigas | os submarinos lutam contra a escolta inimiga | corta os pares do inimigo que passam pela zona, mesmo sem controle de superfície (S3: os neutros) |

**O que já existe e a missão usa:**
- o combate de zona (`naval_step`);
- o controle pela superfície que sobra;
- o corte de pares por rota (`SeaGraph::reach`) e o comércio por par (`blockaded_pairs`);
- o embargo, que já fecha pares.

A missão só muda onde a frota fica e o que conta na zona.

**Perguntas ao dono** (recomendada primeiro):

| # | Pergunta | Recomendada | Alternativa |
|---|---|---|---|
| MF1 | O que o jogador comanda? | forças-tarefa: a marinha repartida em grupos (por tipo e por parcela), cada um com zona e missão, como as divisões em terra | a marinha inteira, uma zona e uma missão |
| MF2 | Mudar de zona leva tempo? | sim: semanas pela distância no grafo marítimo, sem lutar no caminho | na hora |
| MF3 | O que faz a escolta? | segura aberta a rota própria naquela zona enquanto for ao menos tão forte quanto o inimigo presente | reduz a perda numa parcela (pede a perda proporcional da S2) |
| MF4 | Bombardear a costa entra agora? | sim, como fogo somado ao segmento de terra do estado costeiro | depois, com o desembarque |
| MF5 | Atacar o comércio corta sem controle? | sim: os submarinos cortam os pares do inimigo na zona até a escolta inimiga os vencer (os neutros pela S3) | só com controle de superfície |
| MF6 | E a IA? | segue a regra natural; as missões dela vêm com a IA estratégica | a IA escolhe missões já |

**Feito** (chave `fleet_missions`, desligada; **save 57**; comando 61 `SetFleetMission`; o dono
respondeu MF1 a MF6 pela recomendada, MF1 com forças-tarefa e MF2 com trânsito em semanas):
- **Forças-tarefa (MF1):** `war::sea::TaskForce`, por país e número: uma parcela (por mil) de
  cada tipo de navio, pela chave do tipo, e uma missão. Os navios que nenhuma força-tarefa toma
  seguem a regra natural. A parcela é do número de navios de cada tipo naquela semana; as perdas
  saem de todos, por tipo e geração, como antes.
- **Missões:** regra natural, controlar uma zona, bloquear um inimigo, ficar no porto, e as três
  novas:
  - **escoltar (MF3):** na zona, enquanto a escolta tiver ao menos a superfície do inimigo
    presente, a zona não fecha os pares do próprio país, mesmo que o inimigo a controle;
  - **bombardear a costa (MF4):** de uma zona, contra um estado costeiro inimigo; enquanto o país
    controla a zona, um décimo da força de canhão de superfície da força-tarefa (`fleet.ron`,
    `bombard_per_mille`, **valor de desenho**: os canhões do combate naval e o fogo de terra não
    têm conversão calibrada, como o ar sobre a terra) soma ao fogo dos segmentos de terra daquele
    estado (`WarState::bombard`, lido por `fight`);
  - **atacar o comércio (MF5):** submarinos numa zona contra um inimigo: enquanto sobrar submarino
    depois da escolta inimiga na zona, os pares do inimigo que passam por ela ficam cortados, sem
    controle de superfície; quem ataca entra como bloqueador. Os neutros ficam como na S3: o corte
    pega o comércio do inimigo com eles, e nada acontece entre quem ataca e o neutro.
- **Viagem (MF2):** mudar de zona leva semanas pela distância no grafo marítimo (`reach`, km),
  a 3.600 km por semana (12 nós, **valor de desenho**, `fleet.ron`); na viagem a força-tarefa não
  luta nem controla. Sai de onde está, ou da própria zona de saída na primeira vez. A regra
  natural toma posição na hora, como antes.
- **A IA (MF6):** segue a regra natural; as missões dela vêm com a IA estratégica. Com a chave
  `ai_fleet`, escolta e ataca o comércio (FN14, "A frota da IA", abaixo).
- **O que a tela precisa ler** (interface 2): `war::sea::fleet_view` (as forças-tarefa do país,
  com parcela, missão, onde estão e a viagem; as zonas dos portos; a própria zona de saída; a de
  cada inimigo), `WarState::sea` (frotas por força-tarefa, controle, bloqueios, pares cortados) e
  `WarState::bombard`. O comando é `SetFleetMission { tag, force, share, mission }`; parcela vazia
  desfaz a força-tarefa.
- **Medido** (`tests/fleet_missions.rs`, Reino Unido jogado em guerra com a Itália, mundo de
  1925): regra natural por padrão; no porto, sem posição; numa zona longe, a força-tarefa viaja as
  semanas da distância sem posição e chega; metade dos encouraçados no porto deixa o resto na
  posição natural com menos navios; os submarinos italianos na zona de saída britânica, depois
  da escolta, cortam pares britânicos que a superfície britânica dali não fecha, e a Itália entra
  como bloqueadora; a marinha britânica numa zona de porto italiano, segurando-a, soma fogo à
  costa; desligada, a regra natural vale e nada é bombardeado.

**Desembarque colonial.** Os homens só desembarcam se houver rota marítima aberta dos portos
metropolitanos até o porto mantido, sem passar por zona que o inimigo controla. Com a rota
cortada, nada desembarca, e a tela da expedição diz onde: "a rota Marselha–Argel está cortada em
Mediterrâneo ocidental".
- A capacidade continua a dos portos.
- As forças de 1925 não têm navio `transport`: a tropa ia em mercantes requisitados, e a marinha
  mercante não está modelada.
- A capacidade dos transportes entra quando houver navio de transporte ou marinha mercante.

**Ar em terra.**
- Os aviões de cada país se repartem igualmente pelos segmentos dele.
- Em cada segmento, `air_step` dá a superioridade, que entra no termo `air` do `LandSide`, no
  lugar do 0,5 neutro (peso `air_weight`, 25%). As perdas saem das formações.
- O ataque ao solo somado ao fogo fica de fora: o poder aéreo está em valor de equipamento, o
  fogo de terra em `fire_per_unit`, e não há conversão calibrada entre os dois.

**Neutros.** O bloqueio corta o comércio do bloqueado com terceiros. Nesta fatia não acontece nada
entre o bloqueador e o neutro prejudicado: nem relação, nem reputação, nem causa de guerra (os
Estados Unidos em 1917). Fica como entrada da fase 6.

**Conferências** (`tests/war_sea.rs`, mundo de 1925):

| Caso | O que deu |
|---|---|
| Bloqueio da Alemanha (guerra GBR × GER) | O Reino Unido, mais forte, fica no mar do Norte, a saída da Alemanha, e o controla. Corta 51 dos 61 pares que o `tests/blockade.rs` fecha à mão (todo parceiro cujo caminho mais barato até a Alemanha é por mar). Ficam abertos, pelo Báltico e pelo Kattegat: Danzig, Polônia, Lituânia, Letônia, Estônia, Finlândia, Suécia, Noruega, Dinamarca e URSS. Alemanha–Suécia aberta é o caso do teste. O tamanho do erro do bloqueio binário seriam esses 10 pares. A Noruega aberta pelo Kattegat é um limite: na história, o comércio norueguês com a Alemanha passava pelas águas territoriais. |
| Jutlândia | O mar do Norte fica britânico nas 12 semanas. A frota alemã de Versalhes vai de 16 a 8 navios, e a britânica de 303 a 273. |
| Ar em terra | A Alemanha de 1925 não tem força aérea (Versalhes). Contra a aviação francesa, o termo de ar alemão fica em 0,819; com a francesa no chão, em 0,840. O avanço alemão muda 0,12 km por segmento-semana. A França de 1940 com a Luftwaffe só se mede quando a Alemanha tiver aviação (ordens A2, ou um mundo de 1939). |
| Rota colonial | Com a Itália em guerra com a França e controlando o Mediterrâneo ocidental, a rota Marselha–Argel fica cortada nessa zona, e a expedição para. |
| Paz | Sem guerra, o mar fica vazio, e `blockaded_pairs` também. |

**Custo de CPU.** Na grande guerra de um ano (`a_great_war_costs_under_a_seventh_of_the_tick`:
Alemanha, Itália, Hungria e URSS contra França, Reino Unido, Polônia, Tchecoslováquia e
Iugoslávia):
- forças com mar e ar: 64,6 ms de 2.154 ms dos sistemas, ou 3,0%;
- sem mar e ar (o ramo da guerra colonial): 57,7 ms, ou 2,2%;
- ficaram 7 frotas, 5 zonas controladas e 89 pares de comércio cortados;
- a meta da decisão 6 é ficar abaixo de 15%.

### Frentes desenhadas e divisões uma a uma (atrás de `fronts`, desligada)

O dono decidiu FR1 a FR11 em 2026-11-28. FR1, FR2 e FR8 ficaram na alternativa: o jogador desenha
as frentes no mapa, manda as divisões uma a uma, e o trecho da linha sem frente fica vazio. As
demais ficaram nas recomendadas. Código em `war/fronts.rs` e no passo da guerra
(`fight::fight_week`, `system::apply`); regra em `data/military/war.ron`, `fronts`.

| Peça | Como é na vida real | No jogo | Muda a simulação? |
|---|---|---|---|
| A frente (FR1) | um setor da linha com o seu comando | um conjunto de estados do jogador na linha de contato, marcado no mapa; os segmentos dela são os pares (estado dela, estado inimigo vizinho) | só com a regra ligada e para o jogador |
| A divisão (FR2, FR7) | a unidade que o comando move, de 10 a 20 mil homens em 1925 | o exército de terra da metrópole é cortado em divisões de `division_elements` (15 mil homens), com número; as formações seguem guardando homens, equipamento e treino, e as divisões de um tipo as repartem | sim |
| Objetivo (FR3) | o eixo do esforço | um estado inimigo por frente; os segmentos que entram nele pesam `objective_weight` (2 vezes, **valor de desenho**) | sim |
| Reserva (FR4) | o que fica atrás da linha para tapar o rombo | as divisões mandadas para a reserva não lutam; a cada semana `reserve_step` delas (metade, **valor de desenho**) vai à frente que perdeu terreno | sim |
| Trânsito (FR5, FR10) | mover tropa por trem leva dias ou semanas | a divisão que muda de lugar leva semanas pela distância entre os centros das frentes, `rail_km_per_week` (1.000 km por semana, **valor de desenho**, sem fonte); a reserva fica na capital; em trânsito não luta | sim |
| A IA (FR6) | — | sem frentes nem divisões: a regra de antes. O país que o jogador larga volta a ela | não |
| Trecho sem frente (FR8) | uma brecha na linha | ninguém está lá; o inimigo entra se atacar. Só nasce de ato do jogador (tirar um estado de uma frente, apagar uma frente, mandar todas as divisões dela embora) ou de contato novo que a FR9 não cobre | sim |
| A linha anda (FR9) | o setor segue o terreno | a frente segue sozinha: o estado perdido sai, o estado próprio que passa a tocar o inimigo entra na frente vizinha, o estado tomado entra na frente que o tomou; o trecho que o jogador deixou aberto não é preenchido de volta | sim |
| Divisão nova (FR11) | a encomenda e a convocação chegam ao depósito | o que as formações ganham completa as divisões do tipo até o tamanho, e o resto vira divisão nova na reserva | sim |

**Padrão ao começar a guerra:** o jogo cria uma frente por inimigo, cobrindo todo o contato, com
todas as divisões repartidas entre elas pelos estados de cada uma. Ninguém começa com a linha
vazia por não ter clicado. Um inimigo novo ganha uma frente para o contato novo, com a reserva.
Uma divisão sem frente (apagada a frente) não luta nem reforça; o reforço automático é só de quem
está na reserva.

**Perdas:** saem das divisões de cada frente, pela parte da frente, e das formações do tipo de
cada uma, com o equipamento; a reserva e as divisões em trânsito não perdem. O que o jogador
perde fora das frentes (um teatro colonial) sai do exército inteiro, como antes.

**Medido** (`tests/war_fronts.rs`; a União Soviética, jogada, declara à Polônia, e os aliados dela
entram; colapso e queda por ocupação desligados para a guerra seguir):
- a guerra começa com uma frente por inimigo e nenhuma divisão parada, e as divisões somam as
  formações de cada tipo;
- apagada a frente contra a Polônia, os km do trecho aberto aparecem, e a Polônia toma mais
  estados soviéticos em duas semanas do que contra a frente;
- uma divisão mandada à outra frente chega depois de semanas em trânsito;
- uma formação nova vira divisões, e nenhuma fica parada;
- sem jogador, a regra ligada não muda o hash.

**CPU** (`war_fronts::the_cost_of_six_hundred_divisions`, ignorado, rodado no slot): o exército
soviético de 1925 em 532 divisões de um elemento, meio ano de guerra. O sistema de forças gastou
22,1 ms com a regra ligada e 24,1 ms desligada, dentro do ruído: as frentes não pesam.

**Tela** (PR #405, no jogo com a regra): aba "Frentes" na janela Guerra, e uma lente no
mapa.
- **No mapa:** cada frente com a sua cor, e o objetivo marcado. O trecho sem frente aparece em
  **vermelho**, com os km descobertos (`CountryFronts::uncovered`: estado e km). Desenhar é clicar
  em cadeia nos estados próprios da linha (`DrawFront`).
- **Por frente:** nome (o inimigo), estados, homens por km, postura (`SetFrontPosture`), objetivo
  (`SetFrontObjective`), as divisões dela e as que estão a caminho, com as semanas que faltam.
- **Divisões:** a lista com número, tipo, geração, homens, onde está e o trânsito.
  - Seleção de várias de uma vez: clique com arrasto, por tipo, "todas da frente X".
  - Depois, "mandar as selecionadas para a frente Y", para a reserva ou para nenhuma
    (`SendDivisions`).
- **Confirmação:** todo ato que abre um vazio pede confirmação, com o aviso em vermelho e os km:
  - tirar um estado de uma frente;
  - apagar uma frente (`DeleteFront`);
  - mandar embora todas as divisões de uma frente.
- **Reserva:** as divisões nela e a frente que ela reforçou na última semana
  (`CountryFronts::reinforced`).
- **Leitura:** `world.war.fronts.of(país)` → `CountryFronts { fronts, divisions, uncovered,
  reinforced, left_open }`.
- **Semanas de trânsito no clique:** a sessão, que tem as regras e o mapa, troca o
  `SendDivisions` da tela por `SendDivisionsTimed`, com as semanas de cada divisão já contadas.
  O comando grava as semanas no `apply`, mesmo pausado, e a tela lê `Division::transit`. A conta
  é a mesma que o passo semanal fazia: o trilho, mais a semana em que o passo baixava o trânsito
  antes de contar. Um `SendDivisions` antigo, de um registro de comandos, continua esperando o
  passo (`u16::MAX`).
- **Sem divisão vazia:** um resto menor que um décimo de divisão (a reposição de uma fração de
  elemento) entra na menor divisão do mesmo tipo, e não vira uma divisão nova de "0 homens".
- **O que a tela da guerra lê** (`war::record`, save 52):
  - `world.war.record.inputs_of(país)`: o que o apoio leu na semana. São os mortos desta guerra
    por milhão, as semanas, a parte das necessidades básicas de antes que deixou de ser atendida
    (por mil), o povo sob o inimigo (por mil) e o avanço;
  - `world.war.record.rebuild_of(região)`: os níveis destruídos pela guerra, por prédio, e o
    mínimo logo depois da última destruição. `record::back` dá quantos já voltaram e
    `record::by_building` soma tudo. A região sai da lista quando tudo volta;
  - o transporte devastado só entra quando a infraestrutura tiver estado por região.

### As frentes da IA (FN13, chave `ai_fronts`, desligada)

Decisão do dono em 2026-12-03 ("recomendadas"): objetivo nos estados reivindicados e reserva na
frente de maior ameaça. A IA continua sem divisões nem frentes desenhadas (FR6); a regra muda só
como o exército dela se espalha pelos segmentos. Código em `war::fronts::ai_weights` e
`war::fight`; valores em `data/military/war.ron`, `ai_fronts` (VALORES DE PROJETO).
- **O objetivo:** o segmento que entra num estado que o país reivindica (`claims.ron`, `states`,
  nos anos da reivindicação) pesa `objective_weight` (2000, o mesmo do FR3 do jogador). No
  exército de terceira geração, esse segmento vira o objetivo do `allocate_front`, que já
  concentra no caminho dele.
- **A reserva:** `reserve_share` (200 por mil) dos homens fica de reserva e vai, por igual, aos
  segmentos do inimigo mais forte (o de mais fogo por segmento). O resto se espalha pelos pesos.
- **Precisa de `war`.** Desligada, o exército da IA se espalha por igual, como antes. O jogador
  segue com as frentes dele.
- **Teste** (`tests/ai_fronts.rs`):
  - `the_weights`: quatro segmentos, o segundo no objetivo e os dois últimos contra o inimigo mais
    forte, dão 0,64, 1,28, 1,04 e 1,04;
  - `germany_aims_at_the_corridor`: numa guerra alemã contra a Polônia aberta em janeiro de 1925,
    depois de duas semanas, a parte do poder alemão nos segmentos que entram na Pomerânia (o
    Corredor) vai de 19,6% para 30,1% com a chave.
- **Conferência** (`wars_with_ai_fronts`, ignorada, 1925–1950, com `ai_crisis` e as forças de
  1925): a guerra da China contra o Japão, de 1942, é igual com e sem a chave. A China toma a
  única região de Kwantung, num segmento só, e o peso não muda nada nele.
- **Dependência anotada:** o objetivo é o estado reivindicado inteiro, e não há objetivo além da
  reivindicação (a capital, a região industrial). A reserva vai ao inimigo mais forte, não à
  frente que perdeu terreno (o FR4 do jogador).

### A frota da IA (FN14, chave `ai_fleet`, desligada)

Decisão do dono em 2026-12-03 ("recomendadas"): a frota da IA escolta quando o próprio comércio é
cortado e ataca o comércio quando é mais fraca na superfície. Código em `war::sea::ai_parts` e
`war::sea::raid_zone`. Precisa de `war`; não precisa de `fleet_missions`. Nada novo no save:
as partes saem da semana, sem forças-tarefa.
- **Quem:** a marinha de um país sem jogador e sem forças-tarefa. A do jogador segue as ordens
  dele.
- **O ataque ao comércio (MF5):**
  - Quando a superfície do país é menor que a do inimigo mais forte, os submarinos atacam o
    comércio desse inimigo, e o resto fica na regra natural.
  - Atacam na zona que mais corta pares do inimigo por mar (`raid_zone`): os parceiros em paz
    com ele cujas rotas passam todas pela zona; no empate, a zona de número menor.
  - A porta do inimigo quase nunca serve, porque as rotas dele contornam por outras zonas.
  - Se nenhuma zona corta nada, os submarinos ficam com a superfície.
  - Os submarinos tomam posição na hora, como a regra natural, sem a viagem do MF2.
- **A escolta (MF3):** quando o comércio do próprio país foi cortado na semana anterior, a
  superfície escolta na própria porta, em vez da regra natural. A escolta só abre os pares se
  for ao menos tão forte quanto o inimigo presente.
- **Medida** (`tests/ai_fleet.rs`; a Grã-Bretanha, jogada, em guerra com a Itália desde março de
  1925):
  - em maio, os 43 submarinos italianos atacam o comércio britânico na zona 14 e cortam 10 pares
    britânicos;
  - a Itália entra como bloqueadora da Grã-Bretanha;
  - sem a chave, a Itália fica em casa e não corta nada.
  - As regras por partes estão no teste `the_parts_of_the_ai_navy`.
- **Na tela** (janela Guerra, "Bloqueio contra nós"; print 404): cada frota inimiga contra o
  jogador nesta semana, com o país, a zona e os navios, e o modo. Na porta do jogador é bloqueio;
  em outra zona, são submarinos atacando o comércio que só passa por lá (`war_view::Raider`).
  Quando nada está cortado (a escolta ou a frota segura as rotas), a seção sai com o título
  "Frotas inimigas contra nós". Sem a chave, nada muda. Testes `raid_layout` (com e sem a chave).
  No caso do teste (a Grã-Bretanha em 4/5/1925), a Itália ataca o comércio com 43 submarinos no
  Mar do Norte, e 10 pares britânicos estão cortados.

### As forças envelhecem (FN4, chave `force_aging`, desligada)

Decisão do dono em 2026-12-03 ("recomendadas"), desenho aprovado pelo orquestrador com (a) a (d)
abaixo. Código em `war::aging`; o gancho fica em `war::system` (`compute` em janeiro, `apply`,
e `modernize`, que pula os navios e aviões com a chave). Precisa de `war`. Muda o save: as coortes
ficam em `GameWorld::force_ages`.

- **O que envelhece:** navios e aviões. Cada elemento entra numa geração e fica nela: não vira uma
  geração nova no lugar, é substituído. Sem a regra, as esquadras de 1925 nunca saíam e
  `modernize` as passava de geração em geração.
- **O que fica fora:** (a) o exército de terra (o equipamento se gasta e é reposto toda semana, e
  homens não envelhecem como cascos) e os tipos estratégicos, nesta fatia. VALOR DE DESENHO.
- **As coortes:** por país e tipo, o ano em que o elemento entrou.
  - Em 1925 (o primeiro janeiro com a regra) os elementos de cada tipo se espalham por igual
    pelos anos de vida até 1925: (b), VALOR DE DESENHO. Não achei tabela das idades das esquadras
    por país.
  - Cada janeiro as coortes seguem as formações: o que se perdeu sai de todas na proporção, o que
    cresceu entra como coorte do ano anterior.
- **A vida:**
  - navios 20 anos. O Tratado de Washington deixa repor encouraçados e porta-aviões vinte anos
    depois de prontos (cap. II, parte 3, seção I (a); FRUS 1922, vol. I, p. 257). Os outros
    navios, o mesmo número: VALOR DE DESENHO.
  - aviões 8 anos: (d), VALOR DE DESENHO, sem fonte.
- **A baixa:** a coorte que chega à vida sai das formações do tipo, a geração mais antiga
  primeiro. O equipamento dela vira sucata: (c), VALOR DE DESENHO.
- **A reposição da IA:**
  - Um país sem jogador encomenda o que deu baixa, tipo a tipo, na geração mais nova que
    consegue equipar (a fila A2).
  - É um por um, que é o que o tratado permitia: os tetos de tonelagem não são lidos e a força
    não cresce por ela.
  - Encomenda elementos inteiros; a fração fica para o janeiro seguinte (`owed`).
  - A força só cresce pela ameaça (`ai_orders`, FN17), como antes.
  - O jogador repõe o que quiser pelas encomendas dele.
- **O teto do orçamento:**
  - A encomenda de reposição vai para a mesma fila das outras.
  - A fila se paga com o que sobra do orçamento militar da semana depois das necessidades
    (`place_orders`).
  - Se o custo passa do espaço, tudo é cortado por igual.
  - A reposição, portanto, não passa do teto da semana.
- **Medida** (`tests/war_aging.rs`, `aging_1925_to_1939`, ignorado; saída em
  `target/fn4/measure.txt`):
  - Sem a chave, as esquadras ficam iguais de 1925 a 1939.
  - Com a chave, os encouraçados de 1925 que ainda servem em 1939:

    | Marinha | 1925 | 1939, total | 1939, dos de 1925 |
    |---|---|---|---|
    | GBR | 22 | 18,6 | 6,6 |
    | USA | 18 | 14,4 | 5,4 |
    | JAP | 10 | 8,0 | 3,0 |
    | FRA | 9 | 6,7 | 2,7 |
    | ITA | 5 | 3,5 | 1,5 |
    | GER | 8 | 6,4 | 2,4 |
    | SOV | 3 | 1,9 | 0,9 |

  - Os aviões caem com a chave: GBR de 577 para 505, JAP de 548 para 347, FRA de 1.280 para
    1.120. Os porta-aviões britânicos caem de 4 para 3,2.
  - A geração média dos aviões fica em 0 nos dois casos, menos nos EUA (0,34 sem a chave, 0,45
    com ela).
- **Para a calibração (anotado, sem ajustar):**
  - **Modernização longa.** Pelo espalhamento por igual, a regra aposenta um vigésimo dos
    capitais de 1925 por ano, e em 1939 só resta perto de um terço deles. Na história, boa parte
    dos capitais de 1915–20 ainda servia em 1939, modernizados. Candidato: deixar o capital
    modernizado estender a vida, ou espalhar as idades de 1925 pelos anos reais de cada navio.
  - **A tonelagem genérica.** Com 30 mil t por encouraçado, as esquadras de 1925 do jogo passam
    dos tetos de Washington (GBR 660 mil t contra 525 mil t). É por isso que a reposição não lê
    os tetos: lendo, nada seria reposto.
  - **A reposição não chega toda.** A esquadra britânica cai de 22 para 18,6 encouraçados e os
    aviões japoneses perdem um terço, mesmo com a encomenda um por um. Não medi a causa
    (orçamento da semana ou fábrica).
  - **Os quatro valores de desenho:** (a) terra e estratégicos fora, (b) idades espalhadas por
    igual, (c) sucata, (d) aviões 8 anos.
- **Tela:**
  - Nas Agendas, grupo Forças armadas: "Navios e aviões dão baixa em janeiro", de outubro a
    dezembro. Traz os elementos de cada tipo que chegam ao fim da vida e o custo de repô-los na
    geração mais nova, a preço de hoje.
  - Só o jogador a lê como aviso, porque a IA repõe sozinha. Dá para fixar no Acompanhamento.
  - A janela de três meses é VALOR DE DESENHO: sempre ligada, a entrada nunca sairia, porque
    todo ano alguma coorte sai.
  - Teste `bf-client` `aging_warheads` e `aging_warheads_layout`; print 425.

### O teto de ogivas do jogador (FN5, chave `warhead_cap`, desligada)

Decisão do dono em 2026-12-03 ("recomendadas"). Código em `war::system::programmes_week`; o teto
fica em `GameWorld::warhead_caps` e entra pelo comando `GameCommand::WarheadCap { tag, cap }`
(`None` tira o teto).

- **Com a chave:** o programa nuclear de um país com teto só encomenda ogivas até o teto menos
  as que já tem.
- **No teto:** as encomendas de ogiva abertas fecham no que já foi entregue, e o dinheiro do
  estoque não é gasto.
- **Sem a chave:** o teto posto fica guardado, mas não é lido.
- **A tela:** na aba Forças, na seção do programa nuclear, logo abaixo das ogivas: o seletor
  "Sem teto | Com teto" e o teto em passos de dez (ou digitado). Um teto novo começa nas ogivas
  que o país já tem, arredondadas para cima. Só com a chave.
- **Teste:** `the_warhead_cap_is_set_and_lifted`.

### Equipamento comprado fora (atrás de `equip_abroad`, desligada)

Achado da encomenda parada (#395). Em 1925 nenhum país tem a metralhadora, a aviação, o tanque ou
o porta-aviões "difundidos" (`research::Stage::Diffused`). A regra de antes deixava equipar o que
o país não fabrica só com a tecnologia difundida em algum lugar. Por isso 65 países, a Hungria
entre eles, não equipavam nem a infantaria de 1925, e 78 a 81 não equipavam aviação, blindado ou
porta-aviões. O bem do mesmo equipamento se compra fora com a tecnologia só industrial em algum
país (`research::good_exists`): a regra militar estava desalinhada da do bem, e não faltava dado.
O orquestrador decidiu (2026-11-28) alinhar, atrás de chave desligada.

| Peça | Como é na vida real | No jogo | Muda a simulação? |
|---|---|---|---|
| A compra | o país sem indústria de armas compra de quem fabrica (metralhadoras Vickers e Schwarzlose, aviões franceses e britânicos para meio mundo) | a unidade se equipa se um país que a fabrica (toda tecnologia dela industrial lá) comercia com o comprador (`war::system::makers_abroad`) | sim, ligada |
| O comércio de armas como alavanca | embargo de armas; o inimigo não vende | embargo de qualquer dos dois lados (`TariffState::embargoes`) ou guerra entre os dois fecha o vendedor; sem nenhum aberto, "sem fabricante". O bem também não chega: o comércio por par fecha os pares sob embargo e em guerra. A encomenda do Estado, porém, só é procurada fora com `forces_orders_trade` (seção seguinte); sem ela, a unidade se equipa e o bem que o país não fabrica nunca chega | sim |
| Quem fabrica em casa | — | nada muda | não |

**Medido** (`tests/war_equip_abroad.rs`):
- desligada, a Hungria não equipa a infantaria de 1925; ligada, equipa, comprando do Reino Unido,
  entre outros;
- sob embargo de todos os fabricantes, volta a não equipar;
- ao declarar à Tchecoslováquia, a Tchecoslováquia sai da lista de vendedores da Hungria.
- **Dez anos** (`ten_years_with_the_switch`, ignorado):

  | Unidade da geração 0 | Países que equipam, desligada | Ligada |
  |---|---|---|
  | infantaria e infantaria leve | 18 | 83 |
  | caça, ataque, patrulha, transporte aéreo, antiaérea | 5 | 83 |
  | porta-aviões e aviação naval | 3 | 83 |
  | blindado | 2 | 83 |

  - Em 1935 a IA não tem nenhuma encomenda na fila, com a chave ou sem ela: em paz ela não
    encomenda. O efeito fica na modernização das forças e no que o jogador pode encomendar.
  - Os bens militares sobre o PIB mundial ficam em 4,93 % nos dois casos; o hash muda ligada.

**Tela:**
- a encomenda diz "comprado fora: Reino Unido, França, Alemanha e mais N países";
- ou "Sem fabricante", com o motivo: embargo, guerra ou tecnologia que ninguém fabrica.

### A encomenda das forças lá fora (atrás de `forces_orders_trade`, desligada)

Sem a chave, o que o Estado compra entra na demanda **depois** do comércio. Quem não fabrica a arma
não a recebe, mesmo com fabricante de sobra no mundo.

| Peça | Como é na vida real | No jogo | Muda a simulação? |
|---|---|---|---|
| O que se procura fora | arma, munição, combustível, veículo e eletrônico das forças | tudo o que as forças encomendam e é comerciável, já cortado pela verba (`war::system::state_purchases`), entra na procura do comércio com as famílias e as fábricas. Obra, manutenção, compra civil do Estado, programa nuclear e conversão de fábrica ficam como antes | sim, ligada |
| Quem recebe | — | o bem importado se rateia pelo país: `buy_ratio` é um só por bem, e o combustível que chega é dividido com os civis | sim |
| O vendedor | o fabricante atende antes o próprio exército | a encomenda de casa sai do que sobra para exportar, até em quem não importa arma | sim |
| Quem não vende | embargo, inimigo, bloqueio | o par fechado não vende, na própria semana. Relação ruim sem guerra não fecha: a alavanca é o embargo | sim |
| A ogiva | não se compra no mercado | núcleo e montagem têm `tradable: false` | não |
| O dinheiro | o importador paga em divisa | o Tesouro paga o preço de casa. Com `payments_settle` desligada, nada atravessa a fronteira, como em toda importação | não |

- **Exige `trade_by_pair`.** Sem ela a chave não age: o fundo mundial não conhece embargo, guerra nem
  bloqueio.
- **Com `market_orders_trade`**, a encomenda já é procurada fora inteira; esta chave não soma nada.
- **Com `equip_abroad`:** aquela deixa equipar a unidade feita fora, esta traz o bem dela. Limite
  conhecido: `makers_abroad` não olha bloqueio nem fechamento datado, então o país bloqueado pode
  equipar a unidade e ficar com falta do bem.

Testes: `crates/bf-sim/tests/forces_orders_trade.rs`. Efeito em 101 anos: **não medido**; espera a
decisão do dono sobre as chaves da guerra que mudam o mesmo consumo.

## O que falta para ligar ao tick

### Funções que faltam à guerra (ordem do orquestrador, 2026-11-24)

Só funcionalidade, desenho antes do código; a calibração fica no roteiro de "Calibração prevista".
1. **Terra arrasada:** #360 (chave `scorched_earth`), TE1 a TE5 decididas nas recomendadas.
2. **Movimento contra a guerra:** #362 (chave `anti_war`), AW1 a AW6 decididas nas recomendadas.
3. **Quem investe e quem constrói em terra ocupada** (ocupação): hoje a construção não conhece o
   controle, e o dono segue investindo e reconstruindo na região que o inimigo ocupa (medido na
   seção "Terra arrasada": 524 níveis queimados, a diferença cai a 128 em nove meses; vale também
   para a devastação do combate). A regra pedida: o dono não constrói em terra que não controla; o
   ocupante só o que decidir. Desenho antes.
4. **Frentes como objeto de comando (G2):** por último, com esboço de tela para a interface.
5. **O laço China→Japão a cada 5 anos** (achado do estudo da independência, 2026-12-04;
   `borders.pt-BR.md`, "Ligar a regra (RD1)"). No perfil cheio, a China exige do Japão e declara
   guerra a cada 5 anos: 5 vezes de 1962 a 1987 com 65 chaves, e 16 vezes de 1947 a 2022 com a
   I1. Os 5 anos parecem ser a espera depois de uma crise, e a guerra nunca resolve o motivo.
   Estudar depois do item 3 da lista da independência.

### O plano original (fase 5)

O contrato, os dados e as funções estão prontos e testados. Nada roda ainda. Quando a fase 5
abrir, a ordem proposta é esta, cada passo com o hash e o custo medidos contra a `main`:

| # | Passo | O que entra no estado e no save | Depende de |
|---|---|---|---|
| 1 | **Forças no `GameWorld`** | formações por país: tipo, geração, elementos, equipamento que têm, treino, estado onde estão; carga de `forces.ron` na partida | nada novo |
| 2 | **Custo semanal** | as forças compram o consumo (`upkeep`) e a manutenção no mercado, pelo orçamento do Estado, e o transporte do estado onde estão; o equipamento novo entra como compra do Estado à indústria bélica | orçamento e compras do Estado (3c); transporte local (3b) |
| 3 | **Recrutamento e reserva** | homens tirados da força de trabalho pela lei `conscription` (`mobilizable`) e a reserva chamada (`call_up`) | efeitos da política ligados (fase 3); pirâmide por idade (demografia nova, PR #54) para tirar homens por idade |
| 4 | **Doutrina** | geração de cada exército, recalculada uma vez por ano (`readiness`, `next_generation`) | indicadores de educação dos oficiais e de controle político (fase 3) |
| 5 | **Guerra pelo comando do jogador** | estado de guerra entre países, frentes (fronteira contínua no grafo de vizinhança dos estados) e segmentos; passo semanal por segmento (`allocate_front`, `land_step`, `breakthrough`, `supply`); ocupação muda o controle do estado, não o dono | 1–3; terreno (`terrain.ron`) |
| 6 | **Ar e mar** | superioridade por zona (`air_step`); frotas em zonas marítimas, comboio, bloqueio como perda do trecho e do comércio, desembarque (`naval_step`, `SeaGraph::route`) | 5; o comércio da fase 4 roteando pelo mesmo grafo |
| 7 | **Custo e fim** | `WarLedger` por país; perdas por idade na pirâmide e devastação de edifícios e transporte (fila de obras); `exhaustion`; paz pelas exigências | 3–6; tratados da fase 4 (reparações como dívida, desarmamento, cessão de território) |
| 8 | **Escada de crise** | guerra que nasce de crise com exigência e prazo; terceiros entram por aliança e garantia | hostilidade e IA estratégica (fase 6); casus belli e pressão histórica (fase 7) |
| 9 | **Arma nuclear** | estoque e dissuasão na escada (`deterrence`, `escalation_limits`); a fatia de uso por último | tecnologia `atomic_bomb` difundida; tratados com verificação (fase 4) |

Até o passo 8, a guerra começa só por comando do jogador ou de teste; a IA não declara. Orçamento:
a guerra mundial de 1939, com todos os segmentos ativos, abaixo de 15 % do tick (decisão 6).

**A paz passa pelos tratados (passo 7, pedido do thread dos tratados depois do #145).** A paz é
uma proposta de `treaty_exec::settle` e `queue`, e valem as regras do reconhecimento:
- toda cláusula contínua (defesa, base, desmilitarização, limite de armas, ocupação) pede que quem
  dá e quem recebe se reconheçam (`treaty::recognition_conflicts`);
- pagamento, cessão e dívida passam sempre;
- em 1925, só os EUA não reconhecem a URSS, a Mongólia é reconhecida só pela URSS e o Tibete por
  ninguém. Uma paz com ocupação entre EUA e URSS seria recusada sem reconhecimento antes;
- o país criado pela paz (`ReleaseCountry`) é reconhecido só pelos signatários, e já pode estar
  em `side_b`;
- na fatia seguinte deles, `queue` devolve o id do acordo e o grava em
  `GameWorld::treaties.agreements` com as cláusulas contínuas. A ocupação e o desarmamento da paz
  moram ali, e o teste mensal de cumprimento lê deles; a guerra não guarda cópia própria.

## Economia de guerra (EG1, atrás de `war_economy`, desligada)

Decisão do dono de 2026-12-02 (EG1, a recomendada): fábricas civis de bens próximos passam a fazer
o bem militar, com custo e semanas de conversão, e voltam do mesmo jeito. Código em
`war/conversion.rs`, regras em `data/military/war_economy.ron`, estado em
`GameWorld::war_economy`. O comando é o `SetWarEconomy`, com o save 60 e o comando 64
provisórios; os reservados são 61 e 65, para depois do 60 e do 64 da guerra.

**Por que mover níveis e não trocar o método:** no jogo, o bem militar só sai dos prédios de
`military_industry`. Então converter é tirar níveis da fábrica civil e pô-los na militar da mesma
região, e voltar é o caminho inverso, para o prédio de origem. Isso cumpre o "mudam de método"
da decisão.

**O problema que resolve** (`docs/ai.pt-BR.md`): com o orçamento de guerra da IA5, a URSS compra
menos de um quinto do que encomenda, porque os seis prédios militares fazem pouco e uma fábrica
nova leva anos.

- **Pares** (por proximidade de insumos e de ofício):
  - automóveis → blindados;
  - máquinas → blindados e artilharia;
  - aviões → aviões militares;
  - estaleiro → base naval;
  - ferramentas → armas leves;
  - eletrodomésticos e utensílios → munição (cartucho e espoleta).
- **Gradual:** os níveis passam seis meses num estoque **em conversão** (`WarEconomyState::batches`),
  parados, e só então chegam à fábrica militar. É o número intermediário que a tela mostra. A
  conta (`converted`) guarda de que prédio veio cada nível, para ele voltar ao mesmo lugar.
- **Fábrica militar nova na região:** nasce com o método da fábrica do tipo com mais níveis no
  país, ou com o primeiro método (a E1). Os níveis que o Estado possui (`econ::industry`) não se
  convertem.
- **Custo:** a reconversão custa ¼ do capital de um nível da fábrica militar. O Tesouro paga em
  compras de máquinas e ferramentas (7 para 3), semana a semana, durante os seis meses, por cima
  da cesta do Estado (`retool`), como o programa nuclear; não há caminho novo de dinheiro. Com o
  Tesouro no vermelho, nenhuma conversão começa.
- **Mão de obra:** os empregados dos níveis em conversão saem da fábrica e vão ao mercado de
  trabalho. O mercado os recoloca, inclusive nas fábricas militares que crescem. Foi assim em
  Detroit: os pedidos iniciais de seguro-desemprego em Michigan foram de 26.800 em novembro a
  192.400 em dezembro de 1941 (*Monthly Labor Review*, mar. 1942, pp. 669–670). Em abril de 1942
  ainda havia cerca de 70 mil desempregados na área de Detroit, uns 60 mil deslocados pela
  conversão ("The Effect of War Displacements on the Detroit General Assistance Program",
  *Social Security Bulletin* 5(11), nov. 1942, p. 27; página contada a partir do início do artigo,
  porque o scan não traz número). Manter a folha pediria um caminho de salário sem posto que a
  economia não tem.
- **Regra histórica** (IA e jogador na regra):
  - **Converter:** em guerra, com um bem militar comprado abaixo de 80 % do pedido, o Estado
    converte por mês até 10 % dos níveis civis de origem daquele bem. Converte no máximo o que
    falta (o pedido que não comprou ÷ o que um nível faz, menos o que já está a caminho) e no
    máximo 80 % de cada prédio civil.
  - **Voltar:** depois de três meses de paz, ou de bens comprados com as fábricas militares abaixo
    de 80 % de uso, voltam 10 % ao mês dos níveis convertidos, com os mesmos seis meses parados.
- **Jogador:** `SetWarEconomy { tag, share }` fixa a parte dos níveis civis de origem a converter,
  de 0 a 1000 ‰, em guerra ou não. Acima do fixado, os níveis voltam. Fixar 0 segura a indústria
  civil mesmo em guerra.
- **Fontes dos pares e do tempo:**
  - Automóveis: a produção de carros para civis parou em fevereiro de 1942, e a indústria passou a
    fazer mais de 200 itens de guerra (War Production Board, *War Production in 1942*, pp. 3 e
    12). Cerca de 60 % da produção de guerra da indústria saía de prédios e máquinas que faziam
    carros (mesma obra, p. 12, estimativa do próprio WPB).
  - O tempo: nas indústrias de bens duráveis a produção de guerra "só começou no meio do verão",
    uns cinco meses depois da parada (mesma obra, p. 13). Daí os seis meses parados.
  - O primeiro M5 da Cadillac, em Detroit, saiu no fim de março de 1942, feito quase à mão
    (Thomson e Mayo, *The Ordnance Department: Procurement and Supply*, 1960, p. 251). Uma
    fábrica de tanques nova levou de sete a oito meses da obra ao primeiro tanque (pp. 228–230),
    **conta minha** sobre as datas do livro.
  - Tratores e máquinas → tanques (Tcheliabinsk): a fábrica Kirov foi evacuada para Tcheliabinsk
    em setembro de 1941 (CIA, *The Tank and Assault Gun Industry of the USSR*, CIA/RR PR-25, 1953;
    **sem página**, o OCR não a mostra). Quando a fábrica de tratores parou e quanto durou a
    reconversão ficou **sem fonte verificada**.
  - O custo da reconversão contra uma fábrica nova: **sem fonte**; o ¼ é valor de desenho.
- **Valores de desenho** (`war_economy.ron`): os pares, os seis meses, ¼ do capital, a cesta da
  reconversão, 80 % de compra, 10 % ao mês, o teto de 80 %, 80 % de uso e três meses de calma.
- **Medida: um ano de guerra URSS × Polônia** (o do #406, com `ai_budget`; teste
  `war_economy::a_year_of_war_with_and_without_the_war_economy`, ignorado). Sem a regra, a URSS
  compra 3 % do que encomenda em abril de 1925 e 18 % em abril de 1926 (3,3 a 4,0 % do PIB). Com
  ela:
  - 254 níveis entram em conversão no primeiro mês e 498 já são militares em abril de 1926, com
    249 ainda a caminho;
  - a compra militar sobe de 13 % da encomenda em outubro de 1925 a 29 % em novembro, quando o
    primeiro lote chega, e a 36 % em abril de 1926 (8,8 % do PIB contra 4,0 % sem a regra);
  - o outro lado é a falta dos bens civis de origem e da reconversão. Em abril de 1926, sem →
    com a regra: máquinas a 1,07 → 2,52 vezes o preço base, sem comprar 0 → 67 %; ferramentas
    1,33 → 3,15, sem comprar 24 → 73 %; utensílios 1,07 → 1,37, sem comprar 8 → 32 %;
    eletrodomésticos 1,16 → 1,43, sem comprar 17 → 36 %. Os automóveis quase não mudam (1,02 →
    1,03), porque a URSS de 1925 quase não os faz;
  - o PIB de 1925 (o que o jogo mede em janeiro de 1926) fica 0,9 % abaixo: 269,0 contra 271,4
    bilhões.
  A falta de máquinas e ferramentas vem dos dois lados: a fábrica de máquinas converte, e a
  reconversão compra máquinas e ferramentas.
- **Neutra:** desligada, 10 anos dão o hash do main. Ligada, sem guerra, também: 101 anos dão o
  hash do main de 101 anos, porque sem guerra nada converte.
- **Esboço da tela** (interface 2, Governo → Orçamento, perto de "Compras do Estado"; ou a aba
  Forças):

  ```
  Economia de guerra                      (•) Regra histórica   ( ) Fixado
    Regra histórica: em guerra, converte 10 % ao mês das fábricas civis próximas
    quando falta bem militar; volta na paz.
    Fixado, ‰ dos níveis civis de origem:  [ 300 ]   de 0 a 1000
    Em conversão: 249 níveis (6 meses parados)   Convertidos: 498 níveis
      automóveis → blindados 120 · máquinas → artilharia 80 · …
    Reconversão desta semana: 12 mi em máquinas e ferramentas
  ```

  A tela lê `WarEconomyState::batches`, `converted`, `fixed` e `retool`.
