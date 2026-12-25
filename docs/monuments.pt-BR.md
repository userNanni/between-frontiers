# Monumentos por decisão

Estado: os marcos de 1925 já estão no mapa, e a regra está na simulação (`bf_sim::monuments`), atrás
da chave `monuments`, **desligada**, com o efeito, o canteiro no mapa e a decisão em Agendas. Segue as decisões do dono
MN1 a MN8, de 2026-12-23, e MN9, de 2026-12-24.

## A regra

Um monumento construído no jogo nasce de uma decisão do país, aparece no mapa depois dela (primeiro
o canteiro, depois o marco pronto) e tem efeito. A data histórica nunca o faz aparecer sozinho.

1. **O que se pode construir.** Só os monumentos da lista em `data/history/monuments.ron` (MN2).
   Cada um existe uma vez no mundo e fica no lugar em que a história o pôs.
2. **Quem decide.** O país que é dono do estado naquele mês, não o de 1925. Enquanto a Malaia for
   britânica, a decisão das Torres Petronas é do Reino Unido.
3. **Quando o jogador pode.** Em qualquer ano, se as condições do monumento valem, o país controla o
   estado e não há outro monumento em obras ali.
4. **Quando a IA constrói** (MN3). Uma vez por mês, dentro da janela do monumento, se as condições
   valem, o país está em paz, não tem outro monumento do Estado em obras e o dinheiro cobre o custo
   inteiro. A obra privada que o governo só autoriza não ocupa a vez do país nem espera por ela (MN9).
   O dinheiro é o caixa acima da reserva e das obras já prometidas, mais o que o Tesouro pode tomar
   emprestado no mês, como nas obras públicas (MN8, `monuments::purse`). Entre os que cabem, fica com
   o primeiro da lista. A janela dá a oportunidade, não a ordem:
   um país em guerra ou sem dinheiro não constrói.
5. **A obra.** Entra na fila de Obras como um prédio próprio, `monument`, no fim do catálogo de
   prédios. Compra pontos de construção no mercado nacional, paga pelo Tesouro, e disputa cimento,
   aço, madeira e operários com as outras obras. Entra no fim da fila, inclusive na do novo dono do
   estado: se faltam pontos no mercado, espera as da frente. Pode mudar de lugar na fila ou ser cancelada; o
   cancelamento perde o que já foi pago, como em qualquer obra, e o monumento volta a "nada".
6. **O prazo.** Nenhuma obra termina antes do prazo histórico: por semana, ela recebe no máximo o
   custo dividido pelo prazo em semanas, no lugar das 26 semanas de `construction::MIN_WEEKS`. Falta
   de material atrasa mais.
7. **A entrega.** O monumento fica pronto, com a data, e não abre nível de fábrica nem emprega
   ninguém.
8. **Estado que muda de dono.** A obra acompanha o estado, como a fila já faz, e o novo dono decide
   se continua. O monumento pronto fica onde está.
9. **Guerra** (MN5). Nenhum monumento é destruído. A obra para enquanto o estado estiver ocupado, com
   a mesma regra de `occupied_works`.
10. **O efeito** (MN1). O país que concluiu ganha **10 por mil de legitimidade**, que diminuem todo
    mês em partes iguais até acabar em **cinco anos**. A soma dos monumentos de um país não passa de
    **20 por mil**. O ganho para se o país perder o estado. Um chefe de governo no cargo soma 50
    (`characters::HEAD_LEGITIMACY`). Os três números são valores de desenho, a medir.

**Simplificação (MN4).** O Empire State, as Petronas, a Torre de Tóquio e o Burj Khalifa não foram
obras diretas do Estado. Na primeira versão a decisão se chama "autorizar" e o Tesouro paga do mesmo
jeito. O certo seria o fundo de investimento privado pagar.

**Obra que a história não concluiu (MN6).** O Palácio dos Sovietes entra. O jogador pode concluí-lo;
a IA também, se as condições dela valerem.

## O que o jogador vê

- **No mapa de perto:** nada, canteiro com andaime ou marco pronto, lido da simulação.
- **Em Agendas:** a decisão com custo, prazo e efeito, confirmação em dois passos e ponto de
  restauração antes. O clique no lugar no mapa leva à mesma decisão; não há segundo painel.
- **Em Obras:** a obra na fila, com o nome do monumento.

## O dado: `data/history/monuments.ron`

Um arquivo só para os marcos que já existiam em 1925 e para os que se constroem no jogo.

```ron
(
    monuments: [
        // Já estava pronto em 1925: aparece sempre, sem regra na simulação.
        (
            key: "eiffel_tower",
            name: (pt: "Torre Eiffel", en: "Eiffel Tower"),
            state: "FRA-…", position: (…, …), model: "eiffel_tower",
            origin: Existing,
            finished: Some(1889),
            source: "…",
        ),
        // Só aparece por decisão.
        (
            key: "cristo_redentor",
            name: (pt: "Cristo Redentor", en: "Christ the Redeemer"),
            state: "BRA-RJ", position: (-43.21046, -22.95192), model: "cristo_redentor",
            origin: Built(
                started: Some("1926"), finished: Some("1931-10-12"),
                window: (1926, 1931),
                points: 288, weeks: 276,
                authorised: false,
                when: [],
            ),
            source: "Wikidata Q79961 (CC0)",
        ),
    ],
)
```

O exemplo da Torre Eiffel só mostra o formato; a lista dos marcos de 1925 entra no PR do dado.

| Campo | O que é |
|---|---|
| `key` | chave estável, gravada no save |
| `state` | chave do estado em `states.ron`, escrita no dado: perto de uma divisa, a posição na imagem do mapa pode cair no vizinho |
| `position` | longitude e latitude do próprio monumento |
| `model` | desenho do cliente, em `assets/map/models/`; um modelo que falta vira um marco simples, sem erro. Todos são geometria própria, feita por código em `tools/models/landmarks.py`, sem modelo de terceiros |
| `started`, `finished` | datas históricas, só referência e base do prazo; `None` sem fonte |
| `window` | anos em que a IA pode começar: do início à conclusão históricos |
| `points` | custo em pontos de construção |
| `weeks` | prazo mínimo |
| `authorised` | verdadeiro para obra privada (MN4) |
| `when` | condições; todas têm de valer. Vazio: sempre |

As condições reaproveitam `Law` e `NotLaw` de `history_entries::Condition`. São novas
`Technology(chave)`, que o país precisa dominar, `NotBefore(ano)`, só para homenagem a uma pessoa, e
`AfterWar(tipo, ano)`, só para homenagem a uma guerra (MN7, abaixo).

### Como o custo foi convertido

Um ponto de construção é um lote de US$ 1.000 de obra a preço-base
(`data/economy/goods.ron`, `construction`). Um custo com fonte passa para dólares pelo câmbio médio
do ano, se preciso, e depois para dólares de 1925 pelo índice de preços ao consumidor dos Estados
Unidos: 17,5 em 1925; 15,2 em 1931; 14,4 em 1937; 14,7 em 1941; 28,9 em 1958; 31,5 em 1965; 44,4 em 1973; 166,6 em 1999; 218,1 em 2010.

- **Índice de preços:** Bureau of Labor Statistics, na tabela do
  [Federal Reserve de Minneapolis](https://www.minneapolisfed.org/about-us/monetary-policy/inflation-calculator/consumer-price-index-1913-).
- **Câmbio:** Banco Mundial, `PA.NUS.FCRF`. Em 1973, 0,7041 dólar australiano por dólar americano.
  Para 1958, 360 ienes por dólar: é o valor de 1960, o primeiro ano da série.

É uma aproximação: o preço da construção não andou igual ao do consumo, e o valor noticiado de uma
obra às vezes inclui terreno e juros.

Os custos sem fonte utilizável são **valores de desenho**, em quatro tamanhos ancorados nos que têm
fonte:

| Tamanho | Pontos | Âncora |
|---|---|---|
| pequeno | 300 | Cristo Redentor, 288 |
| médio | 7.000 | Torre de Tóquio, 4.710; Gateway Arch, 7.222 |
| grande | 50.000 | Empire State, 47.145; Represa Hoover, 56.414; Ópera de Sydney, 57.097 |
| enorme | 120.000 | Burj Khalifa, 120.358 |

## O ano dos marcos de 1925

Só o mapa lê o campo `finished`: é o ano que a dica do mouse mostra, negativo antes de Cristo. Vale a
conclusão da obra; sem ela, a inauguração. Lido em 2026-12-24.

| Marco | Ano | Fonte | Nota |
|---|---|---|---|
| Torre Eiffel | 1889 | Wikidata Q243 | inauguração |
| Tower Bridge | 1894 | Wikidata Q83125 | inauguração |
| Taj Mahal | 1653 | Wikidata Q9141 | abertura, sem referência no item; a UNESCO dá 1631 a 1648 |
| Estátua da Liberdade | 1886 | Wikidata Q9202 | inauguração |
| Coliseu | 80 | Wikidata Q10285 | inauguração, sem referência; o item também traz 81 e 82 |
| Pirâmides de Gizé | 2560 a.C. | Wikidata Q37200 | Grande Pirâmide, data aproximada; o item do conjunto não tem data |
| Arco do Triunfo | 1836 | Wikidata Q64436 | fim da construção |
| Catedral de São Basílio | 1561 | [Museu Histórico do Estado](https://en.shm.ru/museum/hvb/) | o Wikidata só tem o começo, 1555 |
| Big Ben | 1859 | [Wikipedia em inglês](https://en.wikipedia.org/wiki/Big_Ben) | 31 de maio de 1859; o Wikidata só tem o começo da obra e a data do sino |
| Portão de Brandemburgo | 1791 | Wikidata Q82425 | inauguração |
| Templo do Céu | 1420 | Wikidata Q125445 | o conjunto; o salão desenhado queimou em 1889 e foi refeito |

## A lista: 20 monumentos

Datas e coordenadas vêm do Wikidata (CC0), lido em 2026-12-23, ou da página indicada. "D" marca valor
de desenho. Quando a fonte só dá o ano do início, o prazo conta a partir de 1º de julho.

| Chave | Estado | Item | Início | Conclusão | Longitude, latitude | Prazo (semanas) | Pontos |
|---|---|---|---|---|---|---|---|
| `cristo_redentor` | `BRA-RJ` | Q79961 | 1926 | 1931-10-12 | -43,21046, -22,95192 | 276 | 288 |
| `empire_state` | `USA-NY` | Q9188 | 1930-03-17 | 1931-04-11 | -73,98556, 40,74833 | 56 | 47.145 |
| `hoover_dam` | `USA-AZ` | Q172822 | 1931-04-20 [a] | 1936-03-01 [a] | -114,73778, 36,01583 | 254 | 56.414 |
| `golden_gate` | `USA-CA` | Q44440 | 1933-01-05 [b] | 1937-04-19 | -122,47861, 37,81972 | 224 | 35.970 |
| `mount_rushmore` | `USA-SD` | Q83497 | 1927-10-04 [c] | 1941-10-31 [c] | -103,45917, 43,87889 | 734 | 1.179 |
| `palace_of_soviets` | `RUS-MOSKVA` | Q585060 | sem fonte | não concluído | 37,60583, 55,74472 | 500 D | 120.000 D |
| `moscow_university` | `RUS-MOSKVA` | Q2387534 | 1949 | 1953-09-01 | 37,53056, 55,70306 | 218 | 50.000 D |
| `anitkabir` | `TUR-BATI-ANADOLU` | Q615404 | 1944-10-09 | 1953-10 | 32,83694, 39,92500 | 473 | 7.000 D |
| `atomium` | `BEL-BRABANT` | Q180901 | 1956-03 | 1958-03-25 | 4,34139, 50,89500 | 108 | 7.000 D |
| `tokyo_tower` | `JPN-TOKYO` | Q183536 | 1957-06-07 | 1958-12-18 | 139,74556, 35,65861 | 80 | 4.710 |
| `great_hall` | `CHN-ZHILI` | Q72891 | sem fonte | 1959-09 | 116,38750, 39,90333 | 52 D | 50.000 D |
| `valley_of_the_fallen` | `ESP-CASTILLA-LA-NUEVA` | Q940833 | 1940 | 1959-04-01 | -4,15694, 40,64142 | 978 | 50.000 D |
| `cristo_rei` | `PRT-LISBOA` | Q805446 | 1949-12-18 | 1959-05-17 | -9,17139, 38,67861 | 491 | 300 D |
| `national_congress` | `BRA-GO` | Q4155889 | 1956 [d] | 1960-04-21 | -47,86417, -15,79972 | 199 | 50.000 D |
| `gateway_arch` | `USA-MO` | Q2027162 | 1963-02-12 [e] | 1965-10-28 [e] | -90,18497, 38,62461 | 141 | 7.222 |
| `motherland_calls` | `RUS-VGG` | Q1601986 | 1959-05 [f] | 1967-10-15 [f] | 44,53708, 48,74228 | 441 | 7.000 D |
| `sydney_opera` | `AUS-NSW` | Q45178 | 1959 | 1973-10-20 | 151,21490, -33,85706 | 746 | 57.097 |
| `cn_tower` | `CAN-ON` | Q134883 | 1973-02-06 [g] | 1976-06-26 | -79,38715, 43,64275 | 177 | 7.000 D |
| `petronas_towers` | `MYS-FMS` | Q83063 | 1993-03-01 | 1999-08-31 | 101,71167, 3,15778 | 339 | 168.067 |
| `burj_khalifa` | `ARE` | Q12495 | 2004-01-06 | 2009-12-02 | 55,27417, 25,19722 | 308 | 120.358 |

**Páginas das datas**

- [a] Bureau of Reclamation, perguntas sobre a represa
  ([cópia arquivada](https://web.archive.org/web/2023/https://www.usbr.gov/lc/hooverdam/faqs/damfaqs.html)):
  prazo do contrato contado de 20 de abril de 1931, tudo pronto em 1º de março de 1936.
- [b] [Golden Gate Bridge District](https://www.goldengate.org/bridge/history-research/statistics-data/faqs/).
- [c] [National Park Service, Carving History](https://www.nps.gov/moru/learn/historyculture/carving-history.htm).
- [d] É o ano em que começou **Brasília**, pela
  [UNESCO](https://whc.unesco.org/en/list/445/); não achei página com o início do prédio.
- [e] [National Park Service](https://www.nps.gov/jeff/faqs.htm).
- [f] É o **conjunto** de Mamayev Kurgan, pela
  [UNESCO, lista indicativa](https://whc.unesco.org/en/tentativelists/5936/).
- [g] [CN Tower](https://www.cntower.ca/history).

Onde o Wikidata não dá o fim da obra, a conclusão é a data de abertura ou de inauguração: Cristo
Redentor, Universidade de Moscou, Grande Salão do Povo, Vale dos Caídos, Cristo Rei, Congresso
Nacional, Ópera de Sydney, Torre CN e Petronas. Isso alonga um pouco o prazo.

**Fontes dos custos**

| Monumento | Valor na fonte | Fonte |
|---|---|---|
| Cristo Redentor | US$ 250.000 em 1931 | Wikidata Q79961 |
| Empire State | US$ 40.948.900 | Wikidata Q9188, sem referência no item; convertido como dólar de 1931 |
| Represa Hoover | quase US$ 49 milhões, contrato de 11 de março de 1931 | [National Park Service](https://www.nps.gov/articles/nevada-and-arizona-hoover-dam.htm); só o contrato principal, sem usina e canais |
| Golden Gate | US$ 29,6 milhões: estrutura 27,125, engenharia 2,050 e administração 0,423 | [Golden Gate Bridge District](https://www.goldengate.org/bridge/history-research/bridge-construction/construction/); convertido como dólar de 1937. O total de US$ 35 milhões da mesma página inclui o financiamento e uma sobra, que não são obra |
| Monte Rushmore | US$ 989.992,32 | [National Park Service](https://www.nps.gov/moru/learn/kidsyouth/student-guide.htm); convertido como dólar de 1941, embora o gasto venha de 1927 em diante |
| Torre de Tóquio | cerca de 2,8 bilhões de ienes | [Nippon.com](https://www.nippon.com/ja/japan-glances/jg00136/); convertido como valor de 1958 |
| Gateway Arch | US$ 13 milhões | [National Park Service](https://www.nps.gov/jeff/faqs.htm); convertido como dólar de 1965 |
| Ópera de Sydney | 102 milhões de dólares australianos | [Sydney Opera House](https://www.sydneyoperahouse.com/building/interesting-facts-about-sydney-opera-house); convertido como valor de 1973 |
| Torres Petronas | US$ 1,6 bilhão | Wikidata Q83063, sem referência nem ano no item; convertido como dólar de 1999 |
| Burj Khalifa | US$ 1,5 bilhão | Wikidata Q12495, sem referência nem ano no item; convertido como dólar de 2010 |

O Wikidata dá 280 milhões de ienes para a Torre de Tóquio, sem referência, um décimo do que diz a
página usada; o número do Wikidata ficou de fora. O custo da Torre CN continua como valor de desenho:
a página da torre não o traz, e a da enciclopédia que o citaria não abriu.

**Brasília.** O Congresso Nacional representa a construção de Brasília. A IA o ergue em Goiás sem que
a capital do país mude: é uma simplificação.

### Janelas e condições

A janela vai do ano de início ao de conclusão da tabela. As exceções são valores de desenho: Palácio
dos Sovietes, 1931 a 1941, e Grande Salão do Povo, 1958 a 1959. As condições também são de desenho:

| Monumento | Condição | Por quê |
|---|---|---|
| Represa Hoover | `Technology("hydroelectricity")` | é uma usina |
| Palácio dos Sovietes | `Law("one_party_state")`, `Law("state_atheism")` | ergue-se no lugar de uma igreja, para o partido |
| Universidade de Moscou, Grande Salão do Povo | `Law("one_party_state")` | obras do partido no poder |
| Torre de Tóquio, Torre CN | `Technology("television")` | são torres de transmissão |
| Atomium | `Technology("nuclear_fission")` | celebra o átomo |
| Ópera de Sydney, Petronas, Burj Khalifa | `Technology("electronic_computer")` | a estrutura supõe cálculo por computador |
| Anıtkabir | `NotBefore(1938)` | túmulo de Atatürk |
| Vale dos Caídos | `AfterWar(Civil, 1939)`, `Law("no_free_elections")` | memória da guerra civil |
| A Mãe Pátria | `AfterWar(Great, 1943)` | memória de Stalingrado |
| Os demais | nenhuma | — |

### Homenagem a uma guerra (MN7)

O túmulo de Atatürk fica preso ao ano de 1938. As duas homenagens a guerra dependem do que aconteceu
na partida, lido da memória da guerra que a simulação já guarda (`GameWorld::war_memory`,
`war/memory.rs`), sem estado novo:

| Tipo | Vale quando | Chaves de que depende |
|---|---|---|
| `Great` | alguma memória do país, a maior entre a das perdas e a da ocupação, está em pelo menos 250 ‰ de uma memória inteira, e a guerra que a deixou acabou | `war_memory` |
| `Civil` | o país tem memória contra o seu país rebelde (`CivilSetup::rebels_of`), de qualquer tamanho, e a guerra civil acabou, quem quer que a tenha vencido | `war_memory` e `civil_war` |

- **Com alguma dessas chaves desligada**, a guerra não deixa registro, e vale o ano: 1939 para o Vale
  dos Caídos, 1943 para A Mãe Pátria.
- **Com as chaves ligadas, o ano não conta.** Sem a guerra, o monumento não fica disponível.
- **Limite da memória de hoje:** em duas guerras ao mesmo tempo, o país só guarda a primeira
  (`memory::enemy`). Uma guerra civil aberta durante outra guerra ficaria sem registro; a fatia da
  simulação testa esse caso.
- **O limiar de 250 ‰ é valor de desenho.** Pela regra de hoje, são 7.500 mortos por milhão de
  habitantes ou um quarto do povo sob o inimigo.
- **A memória se apaga aos poucos**, com a morte de quem viveu a guerra. Uma guerra pouco acima do
  limiar deixa poucos anos para começar a obra; uma muito maior deixa décadas.
- **A IA continua presa à janela (MN3).** Se a guerra acabar depois dela, só o jogador ergue a
  homenagem.

## Na simulação

- **Chave:** `monuments`, desligada. Com ela desligada, nenhum monumento começa, e dez anos dão os
  mesmos hashes de antes.
- **Comando:** `BuildMonument { tag, monument }`, com a chave do monumento. A sessão confere as
  condições no clique e grava `QueueMonument`, que já leva a obra, como faz com `AddWork` e
  `QueueWork`.
- **IA:** no dia 1º de cada mês, antes de as obras públicas gastarem a sobra do Tesouro
  (`MonumentsMonth`). No máximo um monumento do Estado em obras por país, e no máximo um começo por
  mês; o país do jogador decide sozinho.
- **Estado:** `GameWorld::monuments`, último campo do mundo, só com os iniciados: chave, situação (em
  obras ou pronto), lugar da obra, início, conclusão e quem concluiu. O efeito
  (`monuments::legitimacy`) sai da data de conclusão, entra todo mês em `polity::system` e não é
  gravado.
- **Fila:** o `Project` não muda. Como só há uma obra de monumento por estado, estado e prédio
  `monument` bastam para saber qual é, como em `industry.take_order`.
- **Prédio:** `monument` não produz nem emprega, e fica fora da escolha automática de obras e de
  fábricas. Só entra no catálogo com a chave ligada na carga dos dados.
- **Cancelar e trocar de dono:** `CancelWork` tira o monumento do estado `monuments`; a troca de dono
  usa a transferência da fila que já existe em `borders/op.rs`.

## A vez do país (MN9)

O dono escolheu a opção A em 2026-12-24: a obra que o governo só autoriza (`authorised`, como o Empire
State) não ocupa a vez do país. Sem isso, os quatorze anos do Monte Rushmore seguravam também uma obra
privada. Os critérios são os de "O que vai ser medido", em cinco pares de 101 anos no perfil `rd1`,
binário do commit de estudo `d467a372`.

| Opção | Monumentos por partida | O que muda nos Estados Unidos | Critério |
|---|---|---|---|
| Uma obra por país, sem exceção | 14 | só Rushmore e Gateway Arch | passa |
| **A: a autorizada não ocupa a vez** | 15 nas cinco | Empire State de janeiro de 1930 a janeiro de 1931 | passa |
| B: até duas obras do Estado ao mesmo tempo | 17 nas cinco | também a Hoover (1931–1935) e a Golden Gate (1936–1940) | reprova: o teto era 16 |

- **Na A:** toda obra começada foi concluída, nenhuma começou em guerra, e a maior soma de legitimidade
  foi de 9 por mil. Nenhuma das 15 medidas de PIB passa de |t| 2,8; o PIB mundial muda em média +0,1 %
  em 1950, +0,2 % em 1975, +0,3 % em 2000 e −0,2 % em 2024.
- **Na B, o PIB da Espanha em 1975 caiu 1,5 % em média (|t| 3,9),** embora ela não erga monumento
  nenhum. Três pares a mais decidiriam se era acaso; a rodada parou em dois quando a A foi escolhida, com
  +1,4 % e −3,0 %. A regra escrita antes só mantinha a queda com os três negativos, então o que há aponta
  acaso, sem o terceiro par.
- **Continuam fora na A:** Hoover e Golden Gate, à espera da vez; Vale dos Caídos e A Mãe Pátria, que
  dependem de uma guerra na partida; Ópera de Sydney, pela condição do computador.

## O que vai ser medido

Os critérios ficam escritos antes da rodada. São **cinco pares** de partidas de cem anos por
`tools/bench/cases.py`: cada par parte do mesmo empurrão no estado inicial e só difere na chave
`monuments`. A semente sozinha não serve de repetição, porque só mexe nos personagens. O `bf-bench`
imprime uma linha `monument` a cada começo e fim de obra. Uma diferença conta como efeito quando
**|t| > 2,8** nos cinco pares. Nada liga no perfil `rd1` sem voltar ao dono com a
medição.

| Medida | Critério |
|---|---|
| Chave desligada | hashes de dez anos iguais |
| Quantos a IA ergue em 100 anos | entre 6 e 16 dos 20; nenhum fora da janela, nenhum começado em guerra |
| Ano de início e de conclusão | tabela contra a lista, com o motivo de cada um que não saiu |
| Homenagens a guerra | com as chaves ligadas, nenhuma começada sem a guerra na partida |
| Legitimidade | nenhum país acima do teto de 20 por mil |
| PIB mundial e dos países construtores | diferença média de até 0,5 %; reprova se passar disso com \|t\| > 2,8 |

## O que a medição deu (2026-12-23)

Cinco pares de 101 anos no perfil `rd1`, com o binário do commit `0e11cf7d`. A chave continua
desligada, à espera da decisão do dono.

- **Chave desligada:** a partida de 101 anos termina no mesmo hash da referência.
- **Quantos:** 14 dos 20 em quatro partidas e 13 em uma. Todo monumento começado foi concluído, e
  nenhum começou fora da janela.
- **PIB:** nenhuma das 15 medidas escolhidas antes da rodada passa de |t| 2,8. O PIB mundial muda em
  média +0,1 % em 1950, +0,2 % em 1975, 0,0 % em 2000 e +0,1 % em 2024. Em três países a média passa
  de 0,5 % em 1975, sem se distinguir do acaso: Portugal −1,8 % (t = −1,4), Brasil +1,1 % (t = 0,7) e
  Bélgica +1,1 % (t = 1,0).
- **Guerra e teto da legitimidade:** o `bf-bench` passou a imprimir os dois depois desses pares. Em cinco
  partidas de 101 anos sobre o `main` de 24/12 (três no `228431e7`, duas no `2e62f1dd`), só com a chave ligada, 14 obras começaram e
  foram concluídas em cada uma, nenhuma começou em guerra, e a maior soma de legitimidade foi de 9 por
  mil, para um teto de 20.
- **Chave desligada, sobre esse `main`:** os quatro hashes de referência continuam iguais, inclusive o de
  101 anos.

| Monumento | Na história | Nas cinco partidas |
|---|---|---|
| Cristo Redentor | 1926–1931 | 1926–1931 |
| Monte Rushmore | 1927–1941 | 1927–1941 |
| Palácio dos Sovietes | não concluído | 1931–1940 |
| Anıtkabir | 1944–1953 | 1944–1953 |
| Universidade de Moscou | 1949–1953 | 1949–1953 |
| Cristo Rei | 1949–1959 | 1949–1958 |
| Congresso Nacional | 1956–1960 | 1956–1959 |
| Atomium | 1956–1958 | começa de 1957 a 1958, termina de 1959 a 1960 |
| Torre de Tóquio | 1957–1958 | começa em 1957, termina de 1958 a 1959 |
| Grande Salão do Povo | concluído em 1959 | 1959–1960 |
| Gateway Arch | 1963–1965 | 1963–1965 |
| Torre CN | 1973–1976 | 1973–1976 |
| Petronas | 1993–1999 | 1993–1999, erguidas pelo Reino Unido, que ainda tem a Malásia |
| Burj Khalifa | 2004–2009 | em quatro das cinco; começa de 2004 a 2009, termina de 2010 a 2015 |
| Empire State, Represa Hoover, Golden Gate | 1930–1937 | nunca: o Rushmore ocupa os Estados Unidos de 1927 a 1941, e a regra é uma obra por país |
| Vale dos Caídos, A Mãe Pátria | 1940–1959, 1959–1967 | nunca: pela regra, dependem de uma guerra que o país tenha travado na partida, e é essa condição que a rodada mostra recusada |
| Ópera de Sydney | 1959–1973 | nunca: a condição pede o computador eletrônico em produção industrial, e a Austrália só chega a ele em 1982 nas cinco partidas em que a data foi impressa (de junho a outubro); não é falta de dinheiro |

Dois achados dessa medição, sem mudança de regra:

- **O Rushmore segura os Estados Unidos por 14 anos, e tudo isso é duração da obra.** O prazo mínimo dele na
  lista é de 734 semanas (14,1 anos), o tempo entre as datas históricas de começo e fim (4/10/1927 a
  31/10/1941). A IA começa em 2/1/1927, no primeiro mês da janela, sem espera, e termina em 28/1/1941,
  dias depois do prazo mínimo. O custo não pesa: são 1.179 pontos de construção, contra 56.414 da Represa Hoover.
- **As Petronas saem pelo Reino Unido porque a Malásia ainda é colônia.** Em 1993, o estado das torres
  (`MYS-FMS`) é britânico nas cinco partidas, e a Malásia chega ao fim da partida (2025) como colônia, com o pedido de
  independência recusado. Quem decide isso é a regra da independência, não a dos monumentos.

## Fora da primeira versão

Monumento livre, com nome e lugar escolhidos (MN2); destruição na guerra (MN5); investimento privado
(MN4); turismo e prestígio, que a simulação não tem; geração de energia pela Represa Hoover.
