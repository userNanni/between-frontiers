# Pipeline do mapa

`bf-mapgen` gera a textura de províncias e a lista de províncias e estados a partir do Natural
Earth, do arquivo de donos e das regras de estados de 1925. Roda offline, uma vez por mudança de dado, e o resultado vai para o
repositório.

```bash
cargo run -p bf-mapgen --release
```

## Entradas

| Arquivo | Origem | Licença |
|---|---|---|
| `data/raw/ne_10m_admin_1_states_provinces_lakes.zip` | Natural Earth 5.1.1, Admin 1 com grandes lagos | Domínio público |
| `data/raw/ne_10m_admin_0_countries_lakes.zip` | Natural Earth 5.1.1, Admin 0 com grandes lagos | Domínio público |
| `data/scenario/1925/province_owners.ron` | Escrito à mão para o jogo | CC BY-SA 4.0 |
| `data/scenario/1925/states.ron` | Escrito à mão para o jogo | CC BY-SA 4.0 |

- Os zips são baixados com `curl` na primeira execução e ficam em `data/raw/` (fora do git).
- Cada zip tem o BLAKE3 fixado em `crates/bf-mapgen/src/sources.rs`. Se o Natural Earth publicar
  outra versão no mesmo endereço, a ferramenta para com erro: leia as notas da versão, troque o
  hash e gere de novo.
- O admin-0 só entra para as unidades sem nenhum polígono no admin-1 (bancos de areia, o campo de
  gelo da Patagônia). As que já estão cobertas pelo admin-1 (Bir Tawil, zona-tampão de Chipre) são
  descartadas; das outras fica só a parte que nenhum polígono do admin-1 cobre. A chave delas é
  `ADM0-<A3>`.
- A Antártida (`ATA`) fica fora.

## Arquivo de donos

`province_owners.ron` tem cinco partes:

1. `countries`: dono padrão por `adm0_a3` do Natural Earth. Toda unidade usada precisa de entrada,
   e entrada que não casa com nenhuma unidade é erro.
2. `provinces`: exceções por `adm1_code`. Chave inexistente é erro.
3. `carves`: recortes. Uma máscara em lon/lat corta um pedaço de uma província e cria outra com a
   chave `<adm1_code>~<sufixo>`. Serve para fronteira que é paralelo, meridiano ou mar (Sacalina no
   paralelo 50, Dodecaneso, Curilas) e para enclave pequeno com contorno conhecido (Weihaiwei e
   Guangzhouwan, do OpenHistoricalMap). O de Danzig é desenhado à mão e grosseiro.
4. `excluded_countries`: unidades fora do mapa.
5. `metropoles`: a metrópole de cada dono que tem colônias (ver abaixo). Gera o campo `colony` de
   `provinces.ron`.

Todo dono precisa estar na lista de tags de 1925 (`TAGS_1925` em
`crates/bf-mapgen/src/owners.rs`; vai para `countries.ron` quando ele existir). Colônia de
administração direta pertence à tag da metrópole.

## Metrópole e colônias

Como no Victoria 3, domínios, o Raj, mandatos, protetorados e satélites com tag própria são
súditos e donos das próprias províncias. Colônia de administração direta é província do dono com
`colony: true` (o estado não incorporado do Victoria 3): a população dela entra em `colonies` de
`countries.ron`, nunca nos números nacionais.

O critério é o estatuto da população em 1º de janeiro de 1925, não o mapa jurídico: metrópole é o
território cujo povo tinha os direitos dos cidadãos (ou súditos) do centro do Estado; o resto que o
dono governa direto é colônia, inclusive mandato e protetorado sem tag. É a regra que põe a Argélia,
francesa na lei, entre as colônias, e as dependências da Coroa, fora do Reino Unido na lei, na
metrópole. Cada entrada de `metropoles` tem:

- `countries`: códigos `adm0_a3` cujas províncias, quando são daquele dono, são metrópole. Província
  do dono em outro `adm0_a3` é colônia (recorte herda o `adm0_a3` da província de origem).
- `provinces`: chaves de fora desses países que também são metrópole (as Curilas, recortadas de
  Sacalina).
- `colonies`: chaves dentro desses países que são colônia mesmo assim (os departamentos
  ultramarinos atuais da França).

Dono que não aparece não tem colônia. O `bf-mapgen` recusa país ou chave que não seja do dono,
entrada redundante e dono que fique sem metrópole ou sem colônia. Testes:
`cargo test -p bf-mapgen` (o mapa gravado bate com a lista de donos) e
`crates/bf-sim/tests/countries_1925.rs` (`colonies` em `countries.ron` existe exatamente para os
donos com província colonial).

| Dono | Metrópole | Colônias | Decisão discutível |
|---|---|---|---|
| GBR | Grã-Bretanha e Irlanda do Norte, com a Ilha de Man, Jersey e Guernsey (com Alderney e Sark) | Todo o resto, inclusive Weihaiwei | **Dependências da Coroa:** não fazem parte do Reino Unido nem votam em Westminster, mas a população era de súditos britânicos com os mesmos direitos, sem estatuto colonial; pela regra da população (a mesma da Argélia), são metrópole. 141 mil pessoas, com os números do Reino Unido |
| FRA | França continental e Córsega | Argélia, Tunísia, Marrocos, Síria e Líbano (mandatos), Indochina com Guangzhouwan, AOF, AEF, Madagascar, Índia, Antilhas, Guiana, Reunião, Pacífico | **Argélia:** três departamentos franceses desde 1848, mas a maioria muçulmana era súdita sob o *indigénat*, sem cidadania, com governador-geral, orçamento próprio (1900) e as Délégations financières. A lei a chamava de França; o Estado a governava como colônia. Fica colônia, como no Victoria 3, que exige incorporar. As "velhas colônias" só viram departamentos em 1946; Mayotte era parte da colônia de Madagascar |
| BEL | Bélgica | Congo, Ruanda-Urundi (mandato) | — |
| NLD | Países Baixos europeus | Índias Orientais, Suriname, Curaçao com Aruba, Bonaire, Saba, Santo Eustáquio, São Martinho | A revisão constitucional de 1922 chamou as colônias de partes do Reino, sem mudar o governo delas |
| ESP | Península, Baleares, Canárias, Ceuta e Melilla | Zona do protetorado no Marrocos (com Tânger), Saara, Guiné | Ceuta e Melilla eram praças de soberania ligadas a Cádis e Málaga |
| POR | Portugal com Açores e Madeira (ilhas adjacentes) | Angola, Moçambique, Guiné, Cabo Verde, São Tomé, Timor, Índia, Macau | — |
| ITA | Itália com a Marcha Juliana, Fiume, Zara e o Vaticano | Líbia, Eritreia, Somália, Dodecaneso | O Dodecaneso era possessão, nunca anexado |
| USA | 48 estados, Alasca e Havaí | Filipinas, Porto Rico, Guam, Samoa, Ilhas Virgens, Guantánamo, ilhas menores | **Alasca e Havaí** eram territórios *incorporados* (Organic Act de 1900; Rassmussen v. US, 1905): a Constituição valia por inteiro e o destino era virar estado. Os *não incorporados* dos Insular Cases são colônia |
| JAP | *Naichi*: ilhas principais, Okinawa e Curilas (Hokkaido) | *Gaichi*: Coreia, Taiwan, Karafuto, Kwantung, Mandato dos Mares do Sul | **Coreia** era anexada (1910), mas governada pelo Governo-Geral, fora da Constituição Meiji e da Dieta. **Karafuto** só vira *naichi* em 1943 |
| DEN | Dinamarca e Faroé | Groenlândia | **Faroé** era um *amt* do reino, com cadeiras no Folketing e no Landsting: metrópole. A Groenlândia foi colônia até 1953 |
| AUS | Austrália (estados, territórios federais, Lord Howe, Macquarie) | Papua, Nova Guiné (mandato), Nauru, Norfolk, Ilhas do Mar de Coral | — |
| NZL | Nova Zelândia com Chatham, Kermadec e as subantárticas | Samoa Ocidental (mandato), Ilhas Cook, Niue | As Cook e Niue foram anexadas aos limites da Nova Zelândia em 1901, mas com governo à parte |
| SAF | União Sul-Africana | Sudoeste Africano (mandato), com Walvis Bay | Walvis Bay era da Província do Cabo, mas administrada com o mandato desde 1922 |

Sem colônia: GER (perdeu as suas em 1919), SOV, CHN e os demais. Os três arrendamentos na China
(Kwantung, Weihaiwei, Guangzhouwan) são recortados da província chinesa e são colônia do
arrendatário; a população deles sai de CHN e entra em `colonies` do dono. RAJ conta a Birmânia, província da Índia
Britânica até 1937, como parte dele.

## Saídas

| Arquivo | Conteúdo |
|---|---|
| `assets/map/provinces.png` | PNG cinza de 16 bits, 8192 × 4103. Pixel = id da província (1..N); 0 = água |
| `assets/map/provinces.ron` | `MapFile` de `bf_sim::scenario`: meta, uma linha por província e uma por estado |
| `assets/map/provinces.arcs` | Divisas das províncias em arcos vetoriais, no espaço da `provinces.png`; gerado por `bf-mapgen arcs` (ver "Divisas em arcos") |
| `assets/map/rivers.arcs` | Rios do mapa de perto, no mesmo espaço; gerado por `bf-mapgen rivers` (ver "Rios e ondas de perto") |
| `assets/map/ATTRIBUTION.md` | Crédito ao Natural Earth |
| `target-preview/*.png` | Prévia por dono (`owners-*`) e por estado (`states-*`), com bordas e recortes de conferência. Não vai para o git |

- **Projeção:** Miller cilíndrica, longitude -180..180, latitude 84 N no topo. A altura é a do
  paralelo 58 S arredondada para pixel inteiro; o `lat_bottom` exato (-57,9957) está no `meta`.
- **Rasterização:** um pixel pertence à província cujo polígono contém o centro dele (par-ímpar,
  com buracos). Sem anti-aliasing. Centro em cima de aresta compartilhada fica com um lado só, então
  não há buraco nem sobreposição entre vizinhos.
- **Ids:** províncias ordenadas pela chave e numeradas de 1 a N, sem buracos. Mudar o conjunto de
  províncias renumera.
- **`center`:** polo de inacessibilidade (algoritmo *polylabel*) da maior parte da província, em
  pixels. Fica dentro do polígono mesmo em província em forma de C, onde o centroide cairia fora.
- **`area_km2`:** área geodésica no elipsoide WGS 84, da geometria inteira.
- **`pixels`:** 0 quando a província é pequena demais para ter um centro de pixel. A província
  continua na lista (Vaticano, ilhotas, recifes). Toda tag tem pelo menos um pixel; Mônaco tem 2.
- **Determinismo:** mesmas entradas, saídas idênticas byte a byte. Nada depende de ordem de
  `HashMap`; os testes conferem que o PNG bate com a contagem de pixels do RON.

Testes: `cargo test -p bf-mapgen` (projeção ida e volta, rasterização com buraco, tags, ids
contíguos, PNG coerente com o RON e as regras de estado, ver abaixo).

## Estados

O estado é a unidade da simulação (população, economia); a província fica como unidade de desenho
e, mais tarde, de frente de guerra. Decisão de `docs/architecture.pt-BR.md` ("Quantos estados"):
cerca de 900, com os estados do Brasil, dos EUA e do México inteiros. O `bf-mapgen` agrupa as
províncias segundo `data/scenario/1925/states.ron` e grava em `provinces.ron`:

- `ProvinceDef.state`: id do estado (1..N, contíguo, na ordem das chaves).
- `MapFile.states`: um `StateDef` por estado, com `key` estável (`BRA-SP`, `FRA-BRETAGNE`), `name`
  (nome próprio, na língua da fonte ou da época), `owner`, `colony`, `center` (polo de
  inacessibilidade da maior parte contínua do estado, calculado na textura), `area_km2` e
  `provinces`.

`provinces.png` não muda: o estado é só metadado. Hoje são **870 estados** (220 coloniais), a
partir de 4.606 províncias; o `bf-mapgen` imprime a distribuição por dono e os maiores e menores.

O nome que a tela mostra vem de `assets/i18n/<idioma>/states.ftl` (`state-<KEY>`); o `name` do
mapa só aparece se faltar a chave. Em pt-BR vale o exônimo consagrado (Baviera, Catalunha, Alto
Egito); onde não existe, o nome próprio fica como no mapa. O arquivo `en` repete o `name` do mapa.
Estado novo ou chave renomeada precisa da linha nos dois arquivos; o teste
`every_state_has_a_name` (`crates/bf-client/tests/i18n_keys.rs`) acusa a falta.

### Regras

Aplicadas nesta ordem:

1. `states`: estados explícitos, com a lista de províncias. Cada item é uma chave de província
   (`adm1_code`, chave de recorte `<origem>~<sufixo>`, `ADM0-<A3>`) ou um código ISO 3166-2, que
   pega todas as províncias com aquele código (o Natural Earth parte algumas unidades ISO, como
   Dublin e Manila). Uma província só pode estar num estado explícito.
2. `attach`: ilhotas e fragmentos que entram no estado de outra província (Vaticano em Roma,
   Scarborough em Zambales, a ilha Macquarie na Tasmânia, os fragmentos `+99?` do Natural Earth).
   Origem e destino precisam ter o mesmo dono e o mesmo estatuto colonial.
3. `countries`: regra por `adm0_a3` para o que sobrou.
   - `Admin1`: cada unidade de primeiro nível vira um estado, com chave `<A3>-<sufixo ISO>`.
   - `Whole(name, key)`: a unidade inteira vira um estado. Unidades com a mesma `key` formam um
     estado só (Ilhas de Sotavento, Palestina, Chipre), e uma `key` igual à de um estado explícito
     junta-se a ele: é assim que o "resto" de um país vira um estado (Nord-Norge, Centro do Peru).
   - `Field(field, names)`: um estado por valor de `region` ou `region_sub` do Natural Earth;
     `names` renomeia valores, e valores com o mesmo nome se juntam.
4. Recorte (`~`) fora de estado explícito vira estado próprio (`RUS-KARAFUTO`, `POL-DANZIG`,
   `CHN-KWANTUNG`, `CHN-WEIHAIWEI`, `CHN-GUANGZHOUWAN`, `GRC-DODECANESE`). Unidade sem regra vira
   um estado por província.
5. Um grupo que misturaria donos, ou colônia e metrópole em 1º de janeiro de 1925, é partido: a
   maior parte fica com a chave e o nome, as outras recebem chave própria e o `bf-mapgen` imprime
   uma nota. Hoje nenhum grupo é partido; as regras já separam esses casos.
6. `tiny`: estados sem nenhum pixel que podem existir assim (Gibraltar, Spratly, Ashmore, Coral
   Sea). Todo outro estado precisa de pelo menos um pixel, e entrada de `tiny` que tenha pixel é
   erro.

O `bf-mapgen` recusa seletor que não casa com província, província em dois estados explícitos,
regra para país inexistente, nome de `Field` que não aparece e chave repetida. Testes
(`cargo test -p bf-mapgen`): toda província num estado só, ids contíguos e chaves ordenadas,
nenhum estado mistura donos nem estatuto colonial, contagem entre 850 e 950, pixel ou `tiny`, e
`center` dentro do próprio estado.

### Famílias de regra

| Família | Onde | Como |
|---|---|---|
| Primeiro nível inteiro | EUA (48 estados, Alasca, Havaí, Distrito de Colúmbia), México (31 estados e DF), Canadá, Áustria, Bélgica, Países Baixos, Polônia, Ucrânia e RSFSR (oblasts e repúblicas, perto das *guberniyas* e autonomias de 1925), China, Austrália | `Admin1`, com fusões explícitas onde a unidade moderna não existia |
| Estados de 1925 refeitos com unidades modernas | Brasil, China, Índia britânica, Alemanha, Polônia, Romênia, Coreia, Itália, Argélia, Congo Belga, Nigéria, África do Sul | Listas explícitas por código ISO |
| Regiões históricas | França (regiões de 1956–2015, perto das províncias do Antigo Regime), Reino Unido (regiões estatísticas, Escócia em três), Irlanda (quatro províncias), Espanha (regiões históricas), Japão (regiões tradicionais), Suécia (*landsdelar*), Noruega (*landsdeler*), Finlândia (*läänit*), Tchecoslováquia (terras), Suíça (*Grossregionen*), Turquia (NUTS-1), Pérsia, Iraque (os três vilaiete otomanos), Síria (os Estados do mandato) | Explícitas ou `Field` com `names` |
| Agrupamento por região do Natural Earth | Hungria, Portugal, Sião, Filipinas, Ceilão (as nove províncias), Uganda (as quatro províncias), Sudão anglo-egípcio, Azerbaijão | `Field` |
| País ou colônia inteiro | Países pequenos (Letônia, Estônia, Bulgária em duas, América Central, Uruguai, Paraguai…) e quase todas as colônias (AOF e AEF colônia a colônia, Quênia em três, Tanganica, Rodésias…) | `Whole`, com o nome da época (Haute-Volta, Dahomey, Gold Coast, Nan'yō) |

### Aproximações principais

- **Brasil:** os 26 estados e o DF modernos viram os 20 estados e o território do Acre de 1925:
  Tocantins e o DF atual voltam a Goiás, Mato Grosso do Sul e Rondônia a Mato Grosso, Roraima ao
  Amazonas, Amapá ao Pará. O Distrito Federal de 1925 (a cidade do Rio) não tem unidade própria no
  Natural Earth e fica dentro do estado do Rio de Janeiro. São 21 estados.
- **EUA e México:** unidades modernas; as fronteiras são as de 1925.
- **Alemanha:** Länder modernos (Baden e Württemberg juntos, Hannover e Oldenburg dentro da Baixa
  Saxônia, a Renânia e a Vestfália juntas, Anhalt na Saxônia-Anhalt). Ostpreußen, Pommern,
  Nieder- e Oberschlesien saem das voivodias polonesas; a Lubúsquia entra em Brandemburgo.
- **Itália:** regiões modernas como *compartimenti*: Vale de Aosta no Piemonte, Molise com o
  Abruzzo, Friul no Vêneto; a Venezia Giulia junta Gorizia, Trieste, o Litoral esloveno e a Ístria.
- **França:** Normandia numa peça só; Aquitânia, Centre e Ródano-Alpes partidos em Guyenne,
  Gascogne, Orléanais, Berry-Touraine e Savoie.
- **Índia britânica:** só o primeiro nível moderno. Bengala sai em quatro (oeste com Khulna, Daca,
  Chittagong, Rajshahi), mas as Províncias Unidas, Bihar e os grandes estados principescos não se
  dividem: Hyderabad é Telangana, Mysore é Karnataka, a Rajputana é o Rajastão, a Índia Central é
  Madhya Pradesh. Sylhet vai para Assam, como em 1925.
- **China:** províncias modernas com Chongqing em Sichuan, Hainan em Guangdong, Ningxia em Gansu,
  Pequim e Tianjin em Zhili, Xangai em Jiangsu. Rehe, Chahar e Suiyuan ficam dentro da Mongólia
  Interior.
- **URSS:** oblasts modernos, com fusões onde a divisão é posterior (Moscou e Leningrado com as
  cidades, okrugs autônomos dentro das oblasts, Adiguéia no Kuban). As repúblicas da Ásia Central
  saem por região histórica (Bucara, Samarcanda, Fergana, Khorezm); o Cazaquistão em quatro.
- **Japão:** regiões tradicionais partidas onde passavam de 4 milhões de pessoas (Kantō, Kinki,
  Kyūshū, Tōhoku).
- **Etiópia:** regiões modernas no lugar das províncias de 1925, com Adis Abeba em Shewa.
- **Coreia:** as treze províncias do Governo-Geral, refeitas com as províncias e cidades das duas
  Coreias.

Faltam para chegar a 900, e voltam quando houver desenho abaixo do primeiro nível
(OpenHistoricalMap): Bengala ocidental, Províncias Unidas e Sichuan divididas, os maiores estados
principescos separados das províncias britânicas, e o Distrito Federal brasileiro.

## Aproximações

O Natural Earth tem fronteiras atuais. Onde o primeiro nível administrativo não exprime a
fronteira de 1925, a unidade inteira vai para o dono da maior parte. Todas serão redesenhadas a
partir do OpenHistoricalMap.

### Recortes (fronteira certa, ou quase)

| Recorte | Como | Qualidade |
|---|---|---|
| Dodecaneso (ITA), de Notio Aigaio | Ilhas a leste de 26,2° E | Exato |
| Karafuto (JAP), de Sacalina | Ilha ao sul de 50° N | Exato |
| Curilas (JAP), de Sacalina | Ilhas a leste de 145,2° E | Exato |
| Kwantung (JAP), de Liaoning | Península ao sul de 39,45° N | Retângulo; área próxima da real (3.530 × 3.462 km²) |
| Weihaiwei (GBR), de Shandong | Contorno do OpenHistoricalMap (relação 2848211, CC0), simplificado a 0,004° | Bom: 772 km² de terra contra 746 km² reais (288 milhas², com Liugong). A ilha de Liugong não existe no Natural Earth 1:10m; 45 pixels |
| Guangzhouwan (FRA), de Guangdong | Contorno do OpenHistoricalMap (relação 2889933, CC0), simplificado a 0,004° | Razoável: 986 km² de terra contra 842 km² de terra firme reais (84.244 ha; 1.300 km² com a água da baía). Entram Donghai, Naozhou e Nansan; a sobra vem da costa generalizada do Natural Earth 1:10m e do contorno largo no interior; 48 pixels |
| Danzig (DNZ), de Pomerânia | Polígono desenhado à mão | Grosseiro: 1.593 km² contra 1.966 km² reais |

### Unidade inteira para o dono da maior parte

**Polônia e Alemanha**

- Silésia (Śląskie) → POL. Gliwice, Bytom e Zabrze ficaram com a Alemanha em 1922.
- Opole → GER. Partes do leste foram para a Polônia.
- Pomerânia (Pomorskie), fora Danzig → POL. Lębork, Bytów, Słupsk, Malbork e Sztum eram alemães.
- Grande Polônia (Wielkopolskie) → POL. A franja oeste era alemã.
- Vármia-Masúria → GER. Działdowo (Soldau) era polonês.
- Lubúsquia → GER. Algumas áreas do leste eram polonesas.
- Sarre: o Sarre atual (2.570 km²) é maior que o Território do Sarre de 1925 (1.912 km²).

**Linha polonesa-soviética e Lituânia**

- Minsk e Vitebsk → SOV. Os distritos do oeste (Maladzyechna, Vileyka, Myadzel, Valozhyn,
  Stowbtsy, Nesvizh; Braslaw, Pastavy, Hlybokaye, Miory) eram poloneses.
- Vilnius (condado) → POL. Ukmergė e Širvintos eram lituanos.
- Utena → LTU. Ignalina e Visaginas eram poloneses.
- Alytus → LTU. O sul de Varėna era polonês.

**Fronteiras soviéticas a oeste**

- Odessa → SOV. O Budjak (sul da Bessarábia: Izmail, Bilhorod-Dnistrovskyi, Bolhrad) era romeno.
- Oblast de Leningrado → SOV. O norte do istmo da Carélia (Viipuri) era finlandês; Ivangorod,
  estoniano.
- Carélia (república) → SOV. A Carélia do Ladoga (Sortavala, Suojärvi) era finlandesa.
- Murmansk → SOV. Petsamo era finlandês.
- Pskov → SOV. Petseri (Pechory) era estoniano; Abrene (Pytalovo), letão.
- Sacalina do norte: ocupada pelo Japão até maio de 1925; fica SOV, que tinha a soberania.

**Adriático e Bálcãs**

- Primorje-Gorski Kotar → YUG. Fiume (Rijeka), Abbazia (Opatija) e Cres-Lošinj eram italianos.
- Zadar → YUG. A cidade de Zara era italiana.
- Dubrovnik-Neretva → YUG. Lagosta (Lastovo) era italiana.
- Eslovênia, por município: o Litoral esloveno vai para ITA. Logatec, Žiri e Gorenja vas-Poljane
  ficam YUG, embora uma faixa do oeste (Hotedršica) fosse italiana.
- Vlorë → ALB. A ilha de Saseno era italiana.

**Marrocos**

- Tânger-Tetuão → ESP. A zona internacional de Tânger fica dentro.
- Taza-Al Hoceima-Taounate → FRA. Al Hoceima era da zona espanhola.
- Oriental → FRA. Nador era da zona espanhola.
- Guelmim-Es-Semara → FRA. O enclave de Ifni era espanhol (ocupado só em 1934).
- A República do Rif (Abd el-Krim) controlava em 1925 a maior parte da zona espanhola. Não há tag;
  fica ESP.

**Oriente Médio**

- Meca (região) → HEJ. Ibn Saud tomou Meca e Taif em outubro de 1924; Jidá resistia.
- Al Bahah → HEJ, com a mesma ressalva.
- Aqaba e Ma'an → HEJ. A Grã-Bretanha só anexou a região à Transjordânia em meados de 1925.
- Hodeidah e Hajjah → YEM. A Tihama, com Hodeidah, era do Idrisi de Asir até abril de 1925.
- Al Dali' → YEM. O Imã ocupava a parte do Protetorado de Áden.
- Lahij e o resto do Protetorado de Áden → GBR, embora o Imã ocupasse trechos até 1928.
- Golã: segue o recorte do Natural Earth (Israel ou Síria). Em 1925 era do mandato francês.
- Zona neutra Kuwait-Arábia: segue o recorte atual.

**Ásia**

- Bengala Ocidental → RAJ. Chandernagore era francesa.
- Balochistão → RAJ. Gwadar era de Omã.
- Puducherry: todos os enclaves (Pondicherry, Karaikal, Mahé, Yanam) → FRA.
- Dadra e Nagar Haveli e Damão e Diu → POR.

**Américas**

- Panamá e Colón → PAN. A Zona do Canal era dos EUA.
- Amazonas (Colômbia) → COL. O trapézio de Letícia e a margem norte do Putumayo estavam sob o Peru
  até 1930.
- Chaco paraguaio → PRY. A Bolívia tinha fortins no oeste.
- Tacna → CHL. Tarata voltou ao Peru em setembro de 1925.

**África**

- Al Butnan → ITA. Jaghbub era egípcio até dezembro de 1925.
- As fronteiras do Togo e dos Camarões saem certas no primeiro nível: o Togo britânico está em
  Gana, os Camarões do Sul são Noroeste e Sudoeste, e os do Norte estão na Nigéria.

### Donos sem tag própria

A lista de tags não tem estes casos. Ficam com o dono mais próximo:

| Lugar | Dono | Situação em 1925 |
|---|---|---|
| República do Rif | ESP | Independente de fato |
| Asir e Jizan (Idrisi) | NEJ | Emirado sob proteção saudita a partir de 1926 |
| Novas Hébridas (Vanuatu) | GBR | Condomínio anglo-francês |
| Tonga | GBR | Estado protegido britânico |
| Spratly | GBR | Reivindicação britânica de 1877; França anexa em 1933 |
| Scarborough | USA | Junto das Filipinas |
| Bouvet | GBR | Reivindicação britânica; Noruega anexa em 1927–1928 |
| Bajo Nuevo e Serranilla | COL | Reivindicados pela Colômbia e pelos EUA |
| Campo de gelo da Patagônia | CHL | Sem demarcação |
| Tokelau | GBR | Ilhas Gilbert e Ellice até 1926 |
| Vaticano | ITA | Tratado de Latrão só em 1929 |
| Tânger | ESP | Zona internacional (convênio em vigor em junho de 1925) |
| Sudão | GBR | Condomínio anglo-egípcio |

### Seguindo a lista de tags, contra a data

- Jubalândia → ITA. A transferência do Quênia para a Itália foi em 29 de junho de 1925.
- Svalbard → NOR. A soberania norueguesa entrou em vigor em 14 de agosto de 1925.

## Zonas marítimas

`bf-mapgen seas` corta a água do mapa em zonas marítimas e grava o grafo que a guerra (comboio,
bloqueio, desembarque) e o comércio da fase 4 vão usar. Ele lê a `provinces.png` já gravada, então
as províncias não mudam:

```bash
cargo run -p bf-mapgen --release -- seas            # gera seas.png e seas.ron
cargo run -p bf-mapgen --release -- seas --survey   # lista os polígonos marinhos, para escrever as regras
```

| Arquivo | Conteúdo |
|---|---|
| `data/raw/ne_10m_geography_marine_polys.zip` | Natural Earth 5.1.0, polígonos marinhos com nome (306: oceanos, mares, golfos, baías, estreitos). Domínio público, hash fixo em `sources.rs` |
| `data/map/sea_zones.ron` | Regras escritas à mão: zonas, gelo, estreitos e canais (CC BY-SA 4.0) |
| `assets/map/seas.png` | PNG cinza de 8 bits do tamanho da `provinces.png`. Pixel = id da zona (1..N); 0 = terra ou lago. É para o thread de interface; o cliente ainda não lê |
| `assets/map/seas.ron` | `SeasFile` de `bf_sim::sea`: zonas, contatos, portos, estreitos e canais |

Em uso: **63 zonas**, 98 contatos, 24 estreitos e canais, 713 portos (estado × zona) em 497 estados
costeiros. O `bf_sim::sea::SeaGraph` carrega o grafo (`GameData::seas`) e responde
`route(de, para, opções)`. Nada disso está no tick.

### Recorte

- Cada zona é uma lista de polígonos do Natural Earth, pelo nome. Um polígono pode vir cortado por
  uma caixa lon/lat: assim o Atlântico Norte se divide em oeste, centro, nordeste e sudeste, e o
  Barents, em sul (livre de gelo) e norte. O pixel fica com a primeira zona do arquivo que o
  reivindica, então os mares vêm antes dos oceanos em volta.
- O pixel de água que nenhum polígono listado cobre vai para a zona mais próxima pela água: busca
  em largura na ordem dos pixels, determinística. Isso cobre golfos e baías não listados (179
  polígonos) e a faixa ao sul do Cabo Horn. Água que não toca nenhuma zona (lagos) fica fora.
- São 63 zonas, mais que as cerca de 50 do desenho. As que passaram são os mares pequenos que um
  estreito fecha (Mármara, Azov, Kattegat, Golfo de Finlândia e de Bótnia, Mar Branco) e os
  oceanos partidos para que o comboio tenha onde estar.
- O Cáspio é zona isolada (`isolated`): o único fora da regra de que todo porto alcança todo porto.

### Portos, contatos e distância

- **Porto:** o estado com pixel de terra encostado (vizinhança de 4, com a volta em ±180°) numa
  zona tem porto nela. O peso é a extensão do contato em arestas de pixel, **só geometria**. A
  capacidade do porto vem depois, com a infraestrutura portuária da economia.
- **Contato:** duas zonas com pixels encostados.
- **Distância:** geodésica entre os polos de inacessibilidade das zonas (o mesmo cálculo do
  `center` dos estados) e do centro do estado ao centro da zona. É grosseira: serve para comparar
  rotas, não para medir viagem.

### Estreitos e canais

Critério (pedido do dono): entra o que **pode ser fechado por quem tem as margens e cujo
fechamento muda a rota ou prende uma frota**. O estreito é uma aresta declarada que substitui o
contato natural entre as duas zonas: fechar tira a passagem. Ele também cria a aresta quando a
textura, a cerca de 5 km por pixel, não mostra água (o Bósforo tem 3 pixels).

| Entram | Tipo |
|---|---|
| Gibraltar, Dover, Øresund, os Belts, Messina, Otranto, Dardanelos, Bósforo, Kerch, Bab-el-Mandeb, Ormuz, Malaca (com Singapura), Sunda, Lombok, Tsushima, Tsugaru, La Pérouse, Tartária, Bering, Magalhães | estreito |
| Suez (1869), Panamá (1914), Kiel (1895), Corinto (1893) | canal, fechado antes da data de abertura |

Ficam como contato comum, porque ninguém fecha das margens ou porque há outro caminho ao lado:
Groenlândia–Islândia–Reino Unido, o Canal de Moçambique, o Estreito da Sicília (largo), o
Estreito de Taiwan (passa-se pelo leste da ilha), o Estreito da Flórida, o Canal de Iucatã, Belle
Isle e Cabot (há dois caminhos para o Golfo de São Lourenço) e a Passagem de Drake. Magalhães entra
porque o Cabo Horn fica como contato aberto: fechar o estreito alonga a rota, não a corta.

**Quem controla.** O arquivo grava os estados das margens, nunca o dono. O controlador sai do dono
desses estados no momento (`SeaGraph::controllers`), então muda quando a margem muda de mão.
Margens de donos diferentes (Øresund: Dinamarca e Suécia; Bab-el-Mandeb: Iêmen, Reino Unido,
França e Itália): **basta um fechar**. Uma bateria, um campo minado ou uma frota de um lado só
fecham a passagem, como na prática. Teste: a Suécia fecha o Øresund mas não os Belts, e o Báltico
fica aberto; a Dinamarca fecha os dois, e sobra o canal de Kiel; Dinamarca e Alemanha juntas
fecham o Báltico. **Detentor por tratado** (pedido do orquestrador): o controle por tratado ou ocupação vem antes
do dono da margem. O campo opcional `holders` da passagem guarda país, início, fim de referência e
fonte. O detentor em vigor na data de início é o estado inicial (`Holders::on`), e quem detém fecha
e abre mesmo sem ser dono da margem. As datas de fim são história, não roteiro: quem tira o
detentor é a diplomacia da fase 4 (denúncia do tratado, nacionalização, guerra). Em 1925 há dois:

| Passagem | Detentor | Desde | Fim de referência | Fonte |
|---|---|---|---|---|
| Suez | GBR | 1922-02-28 | 1956-06 | ponto reservado (a) da declaração de independência egípcia de 1922; tratado anglo-egípcio de 1936; retirada concluída em junho de 1956 (Wikipedia) |
| Panamá | USA | 1904-02-26 | 1999-12-31 | Tratado Hay–Bunau-Varilla, arts. III e XXIII (Avalon Project); Tratados Torrijos–Carter (Wikipedia) |

Ficaram de fora, pela fonte:
- **Estreitos turcos:** a comissão internacional de Lausanne (1923–1936) supervisiona, mas não
  fecha. Pela convenção, a Turquia, dona das margens, só pode deter navios inimigos quando
  beligerante, e isso está no `regime`.
- **Gibraltar e Áden:** já são estados próprios do Reino Unido (`GIB` e `YEM-ADEN`), então entram
  como margem.
- **Kiel:** segue alemão. Versalhes só obriga a abrir o canal a quem está em paz com a Alemanha.

Teste: em 1925 o Egito sozinho não fecha Suez e o Panamá não fecha o canal; sem os detentores,
fecham.

**Regime jurídico.** O campo `regime` cita o tratado que governa a passagem, com a fonte, para a
fase 4 ligar "fechar é romper tratado":
- Convenção de Constantinopla de 1888 (Suez);
- Convenção dos Estreitos de Lausanne (1923), em vigor em 1925, depois Montreux (1936);
- Hay–Bunau-Varilla (1903) e Torrijos–Carter (1977), para o Panamá;
- Versalhes, arts. 380–386 (Kiel);
- Convenção de Copenhague de 1857 (estreitos dinamarqueses);
- tratado de limites Chile–Argentina de 1881 (Magalhães);
- passagem em trânsito da CNUDM de 1982, para os estreitos sem tratado próprio.

Sem comportamento agora.

### Gelo

Atributo por zona: livre, sazonal (fechado no inverno do norte sem quebra-gelo) ou permanente
(fechado nas duas estações do jogo sem quebra-gelo). Toda zona com gelo cita a fonte em
`sea_zones.ron` (Wikipedia, NOAA, só fatos). `route` recebe a estação e se há quebra-gelo.

- **Livres:** o Barents sul, onde está Murmansk (a Corrente do Atlântico Norte), e o Mar da
  Noruega. Teste: Murmansk sai para Londres no inverno.
- **Sazonais:**
  - o Mar Branco (Arkhangelsk, de outubro/novembro a abril/maio; teste: fechado no inverno, aberto
    com quebra-gelo);
  - Bótnia e Finlândia (Leningrado);
  - Azov, Okhotsk, Bering, Hudson, Labrador–Baffin, Groenlândia, Golfo de São Lourenço (Montreal
    só passa a ter navegação no ano todo em 1964);
  - o Cáspio.
- **Permanentes:** o Oceano Ártico, o arquipélago canadense e o Beaufort, e também Kara,
  Laptev–Sibéria Oriental e Chukchi. Esses mares abrem só 2 a 4 meses por ano e precisam de
  quebra-gelo na Rota do Mar do Norte (a primeira travessia numa temporada é de 1932). Abertos no
  "verão" do jogo, fariam a rota do Ártico mais curta que Suez já em 1925.

Limite conhecido: o gelo é da zona inteira. O Golfo de Pedro, o Grande (Vladivostok) congela de
dezembro a abril, mas o Mar do Japão é livre; o Bo Hai tem gelo na Baía de Liaodong, mas fica com o
Mar Amarelo. Quando o porto contar (fase 4), o gelo pode ir para o porto.

### Rotas do comércio

A lente do mar desenha o comércio por mar em linhas tracejadas, de porto a porto. É só desenho: o valor
de cada par vem da simulação, mas o traçado e o porto são ilustrativos e não mudam nenhuma conta. O
código está em `crates/bf-client/src/map/water.rs` (caminho) e `trade_routes.rs` (escolha e desenho).

**Quais pares.** Entram os que mais comerciaram por mar no último ano fechado, do maior para o menor, até
somar 80 % do comércio por mar ou 40 linhas. Com o mundo inteiro à vista ficam as 25 maiores. Quem já tem
linha só sai quando cai 10 % abaixo do que uma linha nova precisa, para nada piscar de um ano para o outro.
Antes de fechar o primeiro ano, vale o ritmo do ano até ali. O registro diz, a cada ano, quantas linhas há
e que parte do comércio elas mostram.

**De onde sai.** Da cidade portuária mais populosa do país; sem nenhuma, da costa mais perto da capital.
Porto rio acima (`river` em `data/map/cities.ron`: Londres, Hamburgo, Xangai) segue o curso de
`rivers.arcs` até onde ele chega ao mar. Em linha reta, a água mais perto de Londres é a do Canal, em
Brighton.

**Caminho.** O mais curto em km no globo, com a busca sobre blocos de 8 × 8 texels e cada passo conferido
contra a terra. Gelo permanente fecha, e canal só abre na data dele. Depois a linha é esticada, afastada
até 10 texels da costa onde há espaço e arredondada. A linha pronta é conferida texel a texel: só cruza
terra em cinco passagens que a textura não mostra (Kiel, Dardanelos, Bósforo, Suez e Panamá), a até 3 texels
do eixo. Linha que falha não se desenha, e o registro diz qual.

**Trecho comum.** Onde várias linhas vão juntas aparece uma só, com a soma. A grossura tem quatro degraus,
com cortes tirados dos trechos de 1925 e fixos nos outros anos.

**Corte.** Embargo, guerra e bloqueio tiram a linha do par na mesma leitura em que fecham o comércio.
Apontar para uma linha acende as zonas que, fechadas sozinhas, cortam o maior par dali, ou diz que não há
nenhuma. Esse teste usa as zonas da simulação, não o traçado.

A busca roda numa linha de execução própria, nunca no quadro.

**Testes.** `cargo test -p bf-client --release --lib map::` confere os caminhos, as fozes e o trecho comum. As
imagens saem de `cargo test -p bf-client --release --test shots_sea_routes -- --ignored`, em
`target/screenshots/sea-routes/`; `route_cost`, no mesmo arquivo, mede o quadro com as linhas e sem elas.

### Testes

- `cargo test -p bf-mapgen seas`:
  - o gerador é determinístico num mundo sintético e preenche a água aberta sem tocar no lago;
  - regras quebradas são recusadas;
  - o `seas.ron` gravado bate com as regras e com a contagem de pixels do `seas.png`.
- `crates/bf-sim/tests/sea_zones.rs`:
  - todo porto alcança todo porto, menos o Cáspio;
  - todo estreito liga duas zonas e tem margem;
  - fechar Suez leva Bombaim–Londres para o Cabo;
  - fechar Malaca desvia por Sunda ou Lombok;
  - fechar o Bósforo ou os Dardanelos fecha o Mar Negro;
  - Murmansk segue aberto no inverno e Arkhangelsk não;
  - o controle segue a margem;
  - o Panamá abre em 1914, e Magalhães tem o Horn atrás.
- Duas rodadas do gerador dão os mesmos bytes.

## Divisas em arcos

`bf-mapgen arcs` grava em `assets/map/provinces.arcs` as divisas das províncias em vetor, para o
cliente desenhar de perto sem a escada da `provinces.png`. Precisa dos zips do Natural Earth:

```bash
cargo run -p bf-mapgen --release -- arcs            # gera assets/map/provinces.arcs
cargo run -p bf-mapgen --release -- arcs --survey   # compara também o tamanho com outras tolerâncias
```

Rode de novo sempre que a `provinces.png` mudar. Os polígonos são os mesmos da imagem (exclusões,
recortes, projeção), e o gerador para com erro se eles não reproduzirem a `provinces.png` pixel a
pixel. A geração grava ainda `target-preview/arcs-*.png`, com o vetor sobre a imagem ampliada 12
vezes.

**O que há no arquivo.** Cada divisa aparece uma vez, com a província à esquerda e a província à
direita de quem percorre o arco (0 = água ou fora do mapa). O lado é a província, e não o estado,
porque o cliente pinta, realça e clica por id de província; o estado e o dono saem dela por tabela,
e a divisa entre estados é o arco cujos lados têm estados diferentes. As coordenadas são as da
`provinces.png`, em passos de 1/64 de texel. Algumas ilhas ficam abaixo da borda sul da imagem.

O formato, o leitor (`Arcs::from_bytes`) e a montagem dos anéis de cada província (`Arcs::rings`)
ficam no crate `bf-map`, sem dependências, que o `bf-mapgen` e o cliente podem usar.

**Como os vizinhos se juntam.** No Natural Earth, quase toda divisa interna é igual nos dois
vizinhos, mas não toda. O gerador resolve o resto em inteiros, na grade de 1/64 de texel:

1. Todas as arestas são cortadas onde se cruzam ou se tocam, até só se encontrarem nas pontas.
2. Cada face do desenho sabe quais polígonos a cobrem. Onde dois se sobrepõem, vale o de id maior,
   como na imagem.
3. Buraco com largura média de até 0,25 texel é fresta e vai para o vizinho com a divisa mais
   longa. Os lagos têm mais de 1 texel de largura e continuam água.
4. As arestas entre províncias diferentes viram arcos, de junção a junção.

O resultado é uma partição do plano: não há fresta nem sobreposição entre vizinhos.

**Simplificação.** Um vértice só sai se todo ponto original fica a até 0,04 texel da linha nova
(cerca de 0,25 ponto de tela no zoom máximo, 6 pontos por texel) e se nenhum outro vértice do mapa
está no triângulo que ele forma com os vizinhos. Por isso a simplificação não cruza divisas nem
achata ilhas. São 17.062 arcos e 630.903 pontos,
1,52 MB; sem simplificar seriam 852.189 pontos e 1,95 MB.

**Antimeridiano.** O Natural Earth já corta os polígonos em 180°, e o arquivo mantém o corte, como a
imagem. Os arcos que correm sobre a borda esquerda ou direita do mapa fecham a forma, mas não são
divisa nem costa: `Arcs::is_map_edge` os separa, para não serem desenhados.

**Testes** (sem os zips, contra os arquivos versionados):

- `cargo test -p bf-map`: ida e volta do formato, arquivo danificado recusado e anéis com enclave e
  com pontas que se tocam.
- `cargo test -p bf-mapgen arcs`:
  - toda província tem anéis fechados, e a área bate com os pixels;
  - preenchidos de volta, os anéis só diferem da `provinces.png` a até 1 texel de uma divisa;
  - os arcos só se encontram nas junções, e nenhum tem a mesma província dos dois lados;
  - num mundo sintético, fresta, sobreposição, lago e enclave saem com as divisas certas.
- `cargo test -p bf-mapgen planar`: o corte das arestas e a cobertura das faces.

## Divisas desenhadas de perto

O cliente lê o `provinces.arcs` na carga e o usa de duas formas: o clique e o realce acham a
província pelo vetor, em qualquer distância, e o desenho troca a imagem pelo vetor quando a câmera
se aproxima. O código fica em `crates/bf-client/src/map/vector.rs` e `vector.wgsl`.

**Quando troca.** Longe, cada pixel da tela cobre um ou mais texels da `provinces.png`, e a imagem
basta. Quando um texel passa a cobrir mais de um pixel (`VECTOR_BELOW`), a escada apareceria, e
as províncias e as divisas passam a vir do vetor. As cores, a hachura, o relevo e o realce são os
mesmos nos dois casos, porque só muda de onde o shader lê a província de cada pixel.

**Como desenha.** Na carga, os anéis de cada província viram triângulos (`earcut`) numa malha só, e
cada trecho de arco vira um retângulo de pontas redondas. Quando a câmera se move, a placa de vídeo
desenha as duas coisas em duas texturas do tamanho do mapa na tela:

| Textura | O que guarda em cada pixel |
|---|---|
| províncias (`R16Uint`) | o id da província, 0 na água |
| divisas (`Rgba8Unorm`) | quanto do pixel é divisa de país ou costa, de estado, de província e do país escolhido |

O shader do mapa lê as duas e pinta. Com a câmera parada elas não são refeitas. A espessura da linha
é em pixels e não cresce com a aproximação. O tipo da divisa sai da tabela de donos e estados
a cada desenho, então mudar o dono de uma província não refaz a malha.

A malha é dividida em blocos de 256 × 256 texels, e só os blocos à vista são desenhados.

**Quanto custa.** Medido em 2026-12-23 numa placa integrada (Radeon Vega, Cezanne), a 1920 × 1080,
com a máquina ocupada por outras rodadas:

| Medida | Valor |
|---|---|
| `provinces.arcs` no repositório | 1,5 MB |
| malha na placa de vídeo | 25,3 MB (882 mil triângulos, 631 mil pontos de linha) |
| as duas texturas a 1920 × 1080 | 12,4 MB |
| localizador do clique, na memória | 8,8 MB |
| na carga: ler, montar a malha, montar o localizador | 22 ms, 57 a 133 ms, 17 ms |

| Quadro (mediana, com a leitura da imagem de volta) | Imagem | Vetor |
|---|---|---|
| longe (0,3), câmera em movimento | 39,8 ms | 41,1 ms |
| logo depois da troca (1,05), em movimento | 84,3 ms | 87,4 ms |
| perto (2,5), em movimento | 38,7 ms | 41,1 ms |
| o mais perto (6), em movimento | 37,3 ms | 34,7 ms |

O tempo é quase todo a interface e a leitura da imagem de volta, que o jogo não faz: a tabela serve
para comparar as duas colunas, não para dizer a quantos quadros o jogo roda. Sem placa de vídeo (o
desenho feito pelo processador), o vetor pesa no movimento logo depois da troca: 318 ms contra 95 ms.

**Sem o arquivo.** Se o `provinces.arcs` faltar, estiver danificado ou for de outro mapa, o cliente
registra o motivo no log e continua com a `provinces.png` em todas as distâncias.

**Testes.** `cargo test -p bf-client --lib map::` confere que os triângulos cobrem a área exata de
cada província e que os blocos não deixam nada de fora. `tests/shots_borders.rs` (com `--ignored`)
grava o antes e o depois de Bélgica, Renânia, Egeu e do mapa de clima, e mede o custo por quadro.

## O chão visto de perto

De perto, o mapa político mostra o chão: a cor da terra conforme o clima, as lavouras e o pasto. A
cor do país fica forte junto à fronteira e na costa e enfraquece para dentro, sem sumir: num quadro
sem fronteira, a terra ainda diz de quem é. O código fica em
`crates/bf-client/src/map/ground.rs` e nas funções `plots` e `ground_at` de `map.wgsl`.

**Quando aparece.** Aos poucos, entre 1 e 2,5 pixels por texel (`GROUND_FROM` e `GROUND_FULL`). De
longe nada muda. Só a lente política o mostra, porque as outras falam pela cor. A opção "Terreno e
lavouras no mapa visto de perto", em Ajustes, o desliga.

**De onde vem.** De `land.ron`, por estado: os climas e as áreas de lavoura, pasto e floresta de
1925. O desenho não acompanha a partida. Na carga, os valores vão para uma grade de 8 × 8 texels por
célula, borrada só sobre a terra, para que o chão não mude de repente numa divisa. Os talhões são um
desenho feito no shader: a quantidade segue a parte do estado que é lavoura, mas o lugar de cada um
não vem de dado nenhum.

**Lavoura de deserto, na beira dos rios.** `land.ron` diz quanto de lavoura o estado tem, não onde. No
deserto ela vive da água do rio, então a parte da lavoura que cabe ao clima de deserto (lavoura ×
parte do estado em `hot_desert` ou `cold_desert`) vai para faixas verdes dos dois lados dos rios. É o
que mostra o vale e o delta do Nilo, a Mesopotâmia e o Indo. O código fica em
`crates/bf-client/src/map/banks.rs`:

- A largura sai da área do dado, estado por estado, até 3 texels de cada lado (uns 13 km na latitude
  do Nilo). O que não cabe continua espalhado pelo estado: 58 % no Sind e 60 % no Punjab.
- Dentro do estado, o rio pequeno tem faixa mais estreita que o grande, e a largura ondula ao longo do
  curso (`part`). Isso é desenho: o dado só diz a soma, que não muda.
- Uma faixa com menos de meio texel não se veria. Nesse caso só parte do rio tem lavoura, primeiro os
  rios maiores.
- A faixa é contada a partir da beira do rio como ele é desenhado, mais largo que o de verdade: por
  baixo da água ela se perderia.
- Estado sem clima de deserto, ou de deserto sem rio no mapa, fica como antes. Só muda o que um
  vizinho de deserto deixa passar da divisa, descontado da lavoura espalhada.

O teste `the_farms_of_the_real_rivers_have_the_area_they_are_said_to` mede as faixas do mapa real: a
área fica a menos de 2 % da lavoura do estado, ou a menos de 80 km² (quatro texels) onde ela é pouca.

**Limites.** Oásis longe de rio e canal de irrigação não aparecem. Um estado que só encosta no rio põe
ali a lavoura de lugares longe dele: os Distritos de Fronteira do Egito têm uma mancha larga ao sul de
Luxor, com a lavoura dos oásis e da costa do Mediterrâneo. No Alto Egito a faixa é fina porque os
4 mil km² do estado se dividem por todo o vale. Num
país pequeno, tudo está perto da fronteira e quase só se vê a cor dele.

**Quanto custa.** A grade tem 1024 × 513 células e ocupa 3,2 MB; montá-la leva uns 65 ms, uma vez,
na carga. Por quadro, em 1920 × 1080 numa Radeon Vega integrada, com a máquina ocupada e contando a
leitura da imagem de volta (mediana, câmera parada, desligado → ligado):

| Zoom (px por texel) | Desligado | Ligado |
| --- | --- | --- |
| 0,3 (longe) | 39,6 ms | 40,0 ms |
| 1,05 | 29,7 ms | 35,1 ms |
| 1,7 | 45,4 ms | 51,1 ms |
| 2,5 | 30,2 ms | 37,4 ms |
| 6 (o mais perto) | 45,2 ms | 56,3 ms |

O que vale é a diferença entre as colunas: de 5 a 11 ms de perto, quase nada de longe. A medida se
refaz com `cargo test -p bf-client --release --test shots_ground frame_cost -- --ignored --nocapture`.

## Mata vista de perto

`map/forest.rs` decide onde fica a mata, `map.wgsl` desenha as árvores. São duas fontes, cada uma com
uma função:

- **Quanta mata:** o `forest_km2` de cada estado em `land.ron`, de 1925.
- **Onde:** `assets/map/forest.png`, que ordena os lugares do mais arborizado ao menos. Vem do
  Copernicus Global Land Cover de 100 m, época 2019 (Zenodo 3939050, CC BY 4.0), do mapa de classes:
  mata fechada conta inteira, mata aberta conta metade.

O jogo toma os lugares do estado nessa ordem até completar a quantidade de 1925. Onde hoje há menos
mata que em 1925, como na Mata Atlântica, ela se estende a partir da que restou: o valor dos lugares sem
árvore é a proximidade da mata. **Aí o lugar é palpite.** Onde hoje há mais, como na Europa central,
ficam só os lugares mais densos. Lugares de mesmo valor entram por sorteio fixo.

No mundo as duas fontes dão a mesma área (42,8 milhões de km² em 2019, 42,9 em 1925). A parte de cada
estado sob mata difere menos de 10 pontos em 443 de 866 estados; pelo menos 17 % da mata de 1925 cai onde
não há árvore em 2019 (o Paraná tinha 83 % e hoje tem 39 %). A quantidade herda a fraqueza do
`forest_km2`, contada em `data/scenario/1925/LAND.md`: Alemanha e Polônia saem com menos mata do que
tinham, e o mapa mostra isso.

`python3 -I tools/forest/cover.py read TRABALHO` lê o arquivo de 1,7 GB pela rede, numa conexão só, reduz
cada bloco na memória e só grava a grade se o MD5 do arquivo inteiro bater com o do registro; o bruto não
é guardado. `python3 -I tools/forest/cover.py write TRABALHO assets/map/forest.png` faz a imagem, de
4,5 MB: a cobertura vai em passos de uns 4 %, e o mar é zero. Ela não
depende das divisas: um estado novo ou dividido ordena os seus lugares sozinho.

De perto, os campos arados se juntam no que a mata deixa livre. Sem `forest.png`, o chão só fica mais
verde, como antes. É só desenho, e a mesma opção do chão em Ajustes desliga.

## Rios e ondas de perto

Os rios e as ondas da costa aparecem junto com o chão: na lente política, na mesma aproximação e com
a mesma opção em Ajustes. São só desenho; a simulação não os lê.

**De onde vêm os rios.** Do Natural Earth 1:10m, rios e linhas centrais de lagos, versão 5.0.0,
domínio público. `cargo run -p bf-mapgen --release -- rivers` projeta as linhas, simplifica com a
tolerância das divisas e grava `assets/map/rivers.arcs`: 2265 linhas, 203632 pontos, 467 KB. O formato
é o do `provinces.arcs`, com outro sentido para os lados: `left` é a ordem de grandeza do rio na fonte
mais 1 (1 para os maiores) e `right` é sempre 0. Os canais ficam fora. A linha que passa dentro de um
lago fica: a água a esconde, e onde uma represa atual é terra no mapa o rio continua inteiro.

**Como desenha.** Os rios vão para uma terceira textura do tamanho da tela, pelo mesmo caminho das
divisas (`vs_river` e `fs_river`, em `vector.wgsl`). A mesma textura leva, num segundo canal, as
faixas de lavoura do deserto (ver "O chão visto de perto"). Os grandes aparecem primeiro e mais largos; os pequenos, só
mais perto. Ficam por baixo das divisas, porque muitas seguem um rio. Sem o arquivo, o cliente
registra o motivo no log e segue sem rios.

**Ondas.** De perto, as duas faixas claras ao longo da costa dão lugar a linhas finas, cada vez mais
espaçadas e fracas longe da terra. Não se mexem: o mapa parado não precisa ser redesenhado.

**Limite.** Os cursos são os de hoje, não os de 1925.

**Quanto custa.** Chão, rios e ondas juntos, na mesma medida da seção anterior (câmera parada,
desligado → ligado): 42,7 → 44,3 ms de longe (0,3), 39,3 → 45,2 em 1,05, 39,5 → 46,9 em 1,7,
41,6 → 50,9 em 2,5 e 41,5 → 52,2 no mais perto (6).

## Cidades

De perto, cada estado mostra uma cidade: quarteirões em volta de um centro, com o casario da região,
fábricas e porto. É só desenho; a simulação não lê nada daqui. O dado fica em `data/map/cities.ron`
(851 cidades: estado, nome em português e em inglês, longitude e latitude) e sai de
`python3 -I tools/cities/cities.py`.

**Qual cidade.** A mais populosa do estado em 1950, no Natural Earth 1:10m (lugares povoados); sem
número de 1950, a mais populosa de hoje. Há duas exceções:

- **A capital do país em 1925 vence.** Ela é a cidade do estado mesmo quando não é a maior: Ottawa em
  vez de Toronto (`CAN-ON`), Quito em vez de Guayaquil (`ECU`), Punakha (`BTN`), Jidá em vez de Meca
  (`SAU-HEJAZ`), Pretória em vez de Joanesburgo (`ZAF-TRANSVAAL`) e Wellington em vez de Auckland
  (`NZL-NORTH-ISLAND`). Vale a capital que o jogo tem: a da Austrália é Melbourne, então `AUS-FCT`
  segue a regra geral e mostra Camberra.
- **Cidade fundada depois de 1925 não entra.** Ficam fora Goiânia (1933), Yellowknife (1936),
  Gaborone (1965), El Aaiún (1938), a Bhubaneswar nova (1948), Karaganda (1931), Cancún (1970) e
  Magadan (1929). No lugar vai outra do mesmo estado, escolhida à mão em `tools/cities/chosen.csv`,
  com o motivo.

**Lugar que falta na fonte.** Asaita (`ETH-DANAKIL`), Saint Peter Port, Saint Helier e Pondichéry têm
a coordenada do Wikidata, também em `chosen.csv`. Ficam sem cidade 19 estados, quase todos ilhas
desabitadas ou menores que um texel: `ATC`, `ATF`, `CAN-NT`, `CLP`, `CSI`, `GBR-BOUVET`, `GIB`,
`HMD`, `IOA`, `IOT`, `NFK`, `NRU`, `PCN`, `PGA`, `SHN`, `SPM`, `UMI`, `USG` e `WLF`.

**Nome.** O de 1925 quando o de hoje é outro: o nome oficial com data do Wikidata (CC0) ou o que o
dado do jogo já usa. A lista está em `tools/cities/names.csv`.

**Tamanho.** É o da própria cidade, não o das cidades do estado: Londres tinha 7,8 milhões num estado
de 3,8, e Colônia, 0,4 milhão num de 3,8. O campo `share` de `cities.ron` é a gente da cidade em 1925
sobre a população urbana que o jogo dá ao estado; o cliente multiplica pela população urbana do mês, e
a cidade cresce com ela. Acima de 1, a cidade é maior que o estado. A gente de 1925 vem, nesta ordem:

1. dos censos no Wikidata (CC0), entre os dois anos em volta de 1925, a no máximo 25 anos um do outro
   (`tools/cities/people.csv`);
2. do número de 1950 do Natural Earth (domínio público), vezes a razão entre 1925 e 1950 das cidades do
   mesmo país que têm os dois, puxada para a do mundo onde são poucas;
3. do número de hoje, pela mesma conta, com teto de 300 mil e da população urbana do estado: sem
   número de 1950 na fonte, a cidade era pequena.

É estimativa para desenhar, não dado da simulação: a fonte ora conta o município, ora a aglomeração.
Critério: Londres e Nova York na frente; Tóquio, Paris e Berlim depois; Chicago abaixo delas; Viena,
Buenos Aires e Moscou juntas; Calcutá por último das dez; e Colônia, Southend e Brighton menores que
todas. `python3 -I tools/cities/cities.py --table` mostra a lista.

O raio cresce com a raiz da população, de 0,36 a 3,6 (vezes 1,5 texel, `city::UNIT`); num estado com
menos de 10 mil pessoas em cidades não há cidade (`city::radius`). Ela não passa para o outro lado de
um braço de mar mais largo que meio texel.

**Fábricas e porto.** Vêm da simulação, uma vez por mês (`state_view.rs`). A parte dos
quarteirões de fora que vira fábrica segue a mão de obra da indústria sobre a força de trabalho das
cidades do estado. O cais aparece quando o estado tem porto e a cidade encosta na água. Prédios de
apartamentos entram em 1950 e torres em 1985.

**Navios.** Cargueiros e transatlânticos ficam ancorados diante das cidades à beira-mar. A geometria é
própria, feita em `ship.rs`. Têm navio as cidades com `sea: true` em `cities.ron`: as que ficam a até 3,5 texels do mar de
`assets/map/seas.png`, que não tem lagos (`SHORE`, em `tools/cities/cities.py`). São 295. Três passam na
distância, mas ficam rio acima, entre lagunas ou em canais, e saem à mão: Chester, Matsue e Leeuwarden.

**Portos de rio.** Londres, Hamburgo, Bremen, Roterdã, Antuérpia, Ruão, Bordéus, Xangai e Bangcoc ficam longe
do mar no mapa, mas recebiam navio de mar pelo rio. Têm `river: true` (`UP_RIVER`, em `cities.py`) e um
cargueiro menor atracado na margem norte, para as casas do sul não o cobrirem. É um só, enquanto o estado
comerciar mais que o último estado de mar que tem navio, e não toma o lugar de nenhum deles. Amsterdã fica
sem: o canal que a liga ao mar não está no mapa.

A quantidade vem da simulação, uma vez por mês: os estados com cidade à beira-mar entram em ordem do que
comerciam (`zones::traded`, em "Zonas comerciais").

| Posição do estado | Navios |
| --- | --- |
| 1 a 20 | 2 cargueiros e 1 transatlântico |
| 21 a 70 | 2 cargueiros |
| 71 a 210 | 1 cargueiro |
| daí em diante | nenhum |

Os cortes (`FLEETS`, em `cities.rs`) são de posição, não de valor, e saíram dos números de janeiro de
1925, em que 268 desses estados têm cidade no mapa: o 20º (Fukuoka) comerciava 2,7 vezes o 70º (Dublin), e o
último corte alcança Istambul, a 204ª. Quem já tem o navio só o perde 10 % de posições depois do corte, para ele não sumir e
voltar a cada mês. O navio ocupa a água livre mais próxima do centro, nunca terra, e não muda de lugar
quando chega outro. Sem espaço livre por perto, a cidade fica sem ele.

**Como desenha.** `city.rs` monta a forma por regra, sempre igual para a mesma cidade; `cities.rs`
monta no máximo duas por quadro, quando entram na tela, e desenha todas numa textura própria, com
profundidade e sombra, só quando a câmera ou uma cidade muda. As casas são muito maiores que na vida
real, senão não se veriam. Aparecem entre 4 e 6,5 pixels por texel, na lente política e com a mesma
opção do chão em Ajustes. Para chegar perto delas, a aproximação máxima passou de 6 para 40 pixels por
texel; sem as divisas vetoriais continua em 6, e o mapa de perto fica sem cidades nem marcos.

## Zonas comerciais

De perto, na lente política, um brilho dourado marca as partes do mundo que mais compram e vendem
agora. O jogo lê isso da simulação uma vez por mês, então as zonas mudam ao longo do século. É só desenho: nada volta
para a simulação, e a mesma opção do chão em Ajustes desliga.

**Quanto um estado comercia** (`zones::traded`): o que as fábricas e fazendas dele venderam e o que
usaram na última semana, mais a parte dele, pela renda, no resto que o mercado do país comprou. Tudo aos
preços do mercado nacional. Só contam bens que viajam: ficam de fora serviços e o que se consome dentro
do próprio estado.

**O que é uma zona** (`zones::join`): estados vizinhos do mesmo dono, com os centros a até 250 km do estado
do meio, sem cruzar fronteira. O jogo pega o estado cuja vizinhança mais comercia, junta os vizinhos que
ainda não têm zona e repete. Sem a soma, um país dividido em muitos estados pequenos, como o Japão, ficava
sem nenhuma.

**Quais aparecem.** As que fazem pelo menos 0,15 % do comércio de todos os estados, no máximo 60. O brilho
fica em volta da maior cidade da zona, e a dica do mouse em qualquer estado dela diz a cidade, a parte no
comércio do mundo e quantos estados ela soma. O alcance cresce com a raiz dessa parte, até 45 texels e
nunca mais de 150 pontos da tela; a força, com a raiz da parte dela sobre a da maior.

**Dica do mouse.** Além da cidade e da parte no comércio do mundo, a dica cita até três bens que a zona
vende para fora e três que compra de fora. Saem da mesma tabela, estado por bem, cuja soma dá o
tamanho da zona, mas pelo saldo: o que a zona vende de um bem menos o que ela compra dele. Pelo valor
bruto, em 1925 as 60 zonas tinham algum bem dos dois lados, e quase todas citavam máquinas. Saldo
abaixo de 0,5 % do que a zona vende, ou compra, não é citado; se nenhum passa disso, a linha some.

**Limite.** A simulação não guarda por onde a mercadoria passa. Um porto de passagem, como Roterdã ou
Singapura, só aparece pelo que o próprio estado produz e consome.

## Marcos

Os monumentos ficam em `data/history/monuments.ron`, no formato de `docs/monuments.pt-BR.md`. Os que
já existiam em 1925 (`origin: Existing`) aparecem sempre; os de depois, só quando construídos no jogo.

O marco vai para a cidade a menos de 3 texels dele ou, sem nenhuma perto, para uma vila própria, com o
nome de `town`. Fica no seu lugar real ou, se ali houver água, rio ou outro marco, no ponto livre mais
próximo; ponte vai para cima do rio mais próximo, atravessada. A altura é de desenho, maior que a real.
Entre dois marcos vizinhos, o que vem antes no arquivo fica no lugar e o outro se afasta: por isso a
Estátua da Liberdade não some sob o Empire State. O clique acha o marco onde o desenho o pôs.

**Dica do mouse.** Sobre um marco de 1925, a dica diz o nome e o ano (`finished`, em
`docs/monuments.pt-BR.md`). O contorno sai dos triângulos do desenho, em 24 faixas de norte a sul, com
o vão de um arco incluído. Onde dois se cobrem, responde o da frente.

O chão livre em volta do marco tem a largura e a profundidade dele (`clear` e `deep` em `landmark.rs`),
não um círculo. O afastamento também conta a altura: o que é alto se inclina para o norte na tela, e a
ponta da Torre Eiffel não pode cruzar o Arco do Triunfo. Marco largo encolhe em cidade pequena, até 60 %
do tamanho, para não esconder a cidade: é o caso do Coliseu na Roma de 1925.

**O rio na cidade.** No mapa um rio é um fio, e entre as casas ele se perderia. Por isso ele se
alarga aos poucos dentro da cidade e volta à largura do fio pouco depois da última casa. Rio maior
fica mais largo, e cidade pequena tem rio mais estreito. Sob uma ponte a largura é sempre a mesma,
para a ponte não parecer estar em terra. Casas, marcos e cais guardam distância da água como
desenhada (`River`, em `crates/bf-client/src/map/city.rs`). Valem só os rios de `rivers.arcs`: cidade
sem rio ali não muda.

De antes de 1925 há onze: Torre Eiffel, Tower Bridge, Taj Mahal, Estátua da Liberdade, Coliseu, Pirâmides
de Gizé, Arco do Triunfo, Catedral de São Basílio, Big Ben, Portão de Brandemburgo e Templo do Céu.

O desenho é geometria própria, sem modelo de terceiros: os programas de `tools/models/`
(`landmarks.py`, `monuments.py` e `ancient.py`) geram um arquivo pequeno (`.mesh`) por marco em
`assets/map/models/`, com uma cor por triângulo. Marco sem malha aparece como um obelisco.

Vista de topo, uma ponte vira uma tira. Por isso ela cruza o rio em diagonal quando o rio corre de
leste a oeste, como o Tâmisa.

## A mesa e a câmera

O mapa é uma folha presa a uma mesa de trabalho (`map/table.rs`; a madeira, o feltro e a margem da folha
ficam em `desk`, no `map.wgsl`). É só desenho: nada volta para a simulação.

**Ao afastar.** A câmera para no mapa inteiro. Um segundo gesto, depois de uma pausa de 0,38 s, mostra a
mesa. Arrastar para fora da folha também leva a ela, cada vez mais devagar.

**Ao aproximar.** A folha se inclina aos poucos, até 0,42 rad. O ponto do mapa que está debaixo do ponteiro
continua debaixo dele. Os nomes, os marcadores, a caneta e a lente do mar pedem à câmera onde cada ponto cai
(`Camera::to_screen` e `to_texel`); uma imagem sobre o mapa usa `Camera::paint_image`.

**O que há na mesa.** Pastas, calendário com a data do jogo, telegrama, carimbo, xícara, régua e caneta. Não
são botões. Mudam com o ano, em 1950, 1970 e 1992: tinteiro, rádio, calculadora, telefone celular. O papel
usa o mesmo grão das janelas (`bf_ui_kit::texture`).

**Opções.** Em Ajustes, a mesa e a inclinação se desligam em separado. Sem a mesa, a câmera volta a parar na
beira do mapa; sem a inclinação, o mapa fica plano.

## Fronteiras entre estados

`bf-mapgen borders` grava em `assets/map/borders.ron` o comprimento em km da fronteira entre
cada par de estados vizinhos. É a largura de um segmento de frente, para a densidade da defesa
(`docs/war.pt-BR.md`, "Ritmo da frente"). Ele lê só a `provinces.png` e a `provinces.ron`, sem
fonte bruta:

```bash
cargo run -p bf-mapgen --release -- borders   # gera assets/map/borders.ron (~1 s)
```

Cada aresta de pixel entre dois estados conta o seu comprimento no chão: uma aresta vertical
vale a altura da sua linha, e uma horizontal a largura de um pixel na sua latitude. Os degraus
não são corrigidos. As fronteiras do mapa já são simplificadas, e os degraus as trazem de volta
para perto do comprimento real: Hungria–Romênia dá 443 km contra 432, França–Alemanha 305
contra cerca de 290 em 1925.

## Terreno

`bf-mapgen terrain` grava o terreno de cada estado para o passo de combate em terra. Ele lê a
`provinces.png` já gravada, então as províncias não mudam:

```bash
cargo run -p bf-mapgen --release -- terrain   # gera assets/map/terrain.ron (~10 s)
```

| Medida | Fonte | Licença | Regra |
|---|---|---|---|
| Montanha (parcela) e altitude média | NOAA ETOPO5, elevação em grade de 5′ (`ETOPO5.DAT`, 18 MB, int16 big-endian cru, 2160 × 4320 a partir de 90° N e 0° E) | uso e redistribuição livres, como diz o espelho da PacIOOS; o registro da NOAA não abriu | a célula é montanha quando o desvio-padrão da elevação em 3 × 3 células (cerca de 27 km) chega a 100 m; a altitude média é das células de terra do estado |
| Pântano (parcela) | GLWD v2 (Lehner et al. 2025, doi:10.6084/m9.figshare.28519994), classe dominante onde a área úmida passa de 50 % (`main_class_50pct`, 15″) | CC BY 4.0 | classes que alagam ou são turfa: 8–13, 16–17, 22–31 |
| Rio grande na fronteira | Natural Earth 5.0.0 1:10m `rivers_lake_centerlines` | domínio público | rio (não lago) de `scalerank` até 5; conta a aresta de fronteira entre dois estados a até 1 pixel do rio, com o nome do rio mais encontrado |

O cenário já tem o resto. A floresta vem de `land.ron` (`forest_km2`, do HYDE). A cidade é
calculada na carga, a partir da população urbana de `population.ron` (do HYDE 3.3), dividida
pela densidade urbana de `rules.ron` (22.000 hab/km²). Essa densidade sai de Angel et al., 2010,
*Persistent Decline in Urban Densities*: anexo IV, média de 30 cidades, 238 hab/ha em 1920 e 207
em 1930. São cidades grandes, então a parcela urbana tende a sair baixa. Sobre a licença do HYDE,
vale a nota de `data/scenario/1925/LAND.md` ("Licença do HYDE"): três textos oficiais divergem (CC
BY 4.0, CC BY 3.0 e CC BY-NC-SA 4.0) e o projeto adota o mais restritivo, CC BY-NC-SA 4.0.

O ETOPO5 e o zip do Natural Earth ficam em `data/raw/`, com hash fixo em `sources.rs`. O zip do
GLWD v2 tem 925 MB: o gerador confere o hash lendo-o por fluxo e extrai só o
`main_class_50pct.tif` (84 MB), que depois lê bloco a bloco, sem carregar a grade de 3 gigapixels.
Depois de gerar, os dois podem ser apagados; a próxima rodada baixa de novo.

**Escolhas e limites.**
- **Montanha:** o desvio-padrão da elevação mediano é de 275 m nos Alpes, 225 m no Cáucaso, 181 m
  no Himalaia, 139 m nos Andes, 104 m no Maciço Central, 102 m no Tibete, 96 m nos Cárpatos e 53 m
  nos Apalaches. Nas planícies e estepes fica entre 0 e 12 m. Antes do ETOPO5 foi testada a
  rugosidade do relevo sombreado do Natural Earth; ela separa igual, mas depende da direção da luz.
  O planalto alto e plano (Tibete) não é rugoso, então a altitude média vai à parte: pesa em
  suprimento e aviação quando a guerra ligar.
- **Pântano:** as classes do GLWD só "saturadas sazonalmente" (14, 15, 18, 19) ficam de fora. Com
  elas, os pôlderes holandeses, o vale do Tâmisa e os pampas saíam 70 a 90 % pântano: são solos
  encharcados de várzea lavrada. Mesmo sem elas, o litoral holandês e flamengo segue alto (Zelândia
  85 %), porque o GLWD retrata o presente. Isso fica dito como limite.
- **Rio:** só conta o rio na fronteira entre estados. Rio dentro do estado espera a frente ter
  posição dentro dele.

**Em uso:** 870 estados; 242 com pelo menos metade de montanha, 114 com um décimo de pântano; 455
fronteiras em rio grande. O Reno ocupa a fronteira inteira entre Alsácia e Baden.

**Testes.**
- `cargo test -p bf-mapgen terrain`:
  - a rugosidade separa montanha de planalto num mundo sintético;
  - o rio na fronteira é contado com o nome;
  - as duas medidas são determinísticas;
  - o `terrain.ron` gravado bate com o mapa.
- `crates/bf-sim/tests/terrain_1925.rs`:
  - Alpes, Himalaia e Andes acima de metade montanha;
  - a planície do norte da Europa, as estepes e os pampas abaixo de 5 %;
  - o Tibete acima de 4.000 m;
  - Polésia e Daca com pântano;
  - Londres com cidade;
  - o Reno entre Alsácia e Baden.
- Duas rodadas do gerador dão os mesmos bytes.
