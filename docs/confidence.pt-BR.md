# Confiança: medo do mercado e ciclo emocional

Estado: as séries que a confiança lê são a fatia C1 (`confidence_series`), a dívida privada é a
fatia C2 (`private_debt`) e a confiança é a fatia C3 (chave `confidence`, desligada;
`econ::confidence`; seção "C3: o que entrou", no fim). Decisões do dono de 2026-11-16 no fim do
documento.

A fatia 3c (`state.pt-BR.md`) já tem moeda, banco central, dívida, prêmio de risco, câmbio e o
investimento privado com taxa mínima de retorno. Tudo isso reage a números do presente: o
investidor constrói se o retorno passa do juro real mais 2 pontos, o banco empresta 2 % por semana
da poupança ociosa, o estrangeiro compra título enquanto o prêmio paga. Falta o que fez 1929, 1982
e 2008: **expectativa que se alimenta de si mesma**. Na calmaria todo mundo toma mais risco porque
nada deu errado há anos; quando uma perda passa do limite, todos recuam ao mesmo tempo, e o recuo
produz a perda seguinte. A economia liberal pura (o mercado de Smith, que se ajusta por preço)
explica o equilíbrio; não explica a crise nem a exceção. Este documento propõe o estado que falta.

## A teoria e o que cada fonte dá ao modelo

| Fonte | Ideia | O que vira regra |
|---|---|---|
| Keynes, *The General Theory of Employment, Interest and Money* (1936), cap. 12 | "Espíritos animais": o investimento depende de uma confiança que não é cálculo de probabilidade; com ela baixa, juro baixo não basta | O investimento lê a confiança, não só o retorno e o juro; com medo, cortar a taxa não reacende a obra (armadilha de liquidez já existe no piso zero) |
| Minsky, *Stabilizing an Unstable Economy* (1986); "The Financial Instability Hypothesis" (Levy Institute, working paper 74, 1992) | Estabilidade gera instabilidade: na calmaria o financiamento passa de *hedge* (a renda paga juro e principal) a especulativo (paga só o juro) e a Ponzi (precisa de preço subindo ou de novo crédito) | Medida de fragilidade: parcela da dívida privada cujo projeto não paga o juro corrente. A confiança sobe na calmaria e empurra essa parcela para cima |
| Kindleberger, *Manias, Panics, and Crashes* (1978); *The World in Depression, 1929–1939* (1973) | Ciclo deslocamento → euforia → aflição → pânico; e a Depressão foi mundial e longa porque nenhum país estabilizou o sistema (o Reino Unido não podia, os Estados Unidos não quiseram): mercado aberto para a mercadoria em liquidação, empréstimo anticíclico, câmbio estável, coordenação | Contágio entre países; papel do país que estabiliza (fase 4, diplomacia; e a IA estratégica do hegemon) |
| Fisher, "The Debt-Deflation Theory of Great Depressions", *Econometrica* (1933) | Dívida alta + queda de preços: cada um vende para pagar, o preço cai, a dívida real sobe; quanto mais se paga, mais se deve | A dívida privada é nominal; a deflação (que a 3c já calcula, piso −10 %) aumenta seu peso real e as quebras |
| Bernanke, "Nonmonetary Effects of the Financial Crisis in the Propagation of the Great Depression", *American Economic Review* (1983); Bernanke, Gertler e Gilchrist, "acelerador financeiro" (1996, 1999) | Banco que quebra destrói informação de crédito: o tomador bom também fica sem empréstimo; o patrimônio do tomador cai com a crise e o prêmio de financiamento externo sobe | Crédito bancário cai junto com a confiança dos bancos e com o patrimônio (lucros acumulados) das empresas; o custo do crédito sobe acima do juro do título |
| Diamond e Dybvig, "Bank Runs, Deposit Insurance, and Liquidity", *Journal of Political Economy* (1983); Bernanke, Diamond e Dybvig dividem o Nobel de economia de 2022 | O banco transforma depósito líquido em empréstimo ilíquido; se todos temem que os outros saquem, sacar é racional; seguro de depósito e emprestador de última instância eliminam o equilíbrio ruim | Corrida bancária como limiar da confiança das famílias nos bancos; a lei de seguro de depósito e o banco central como emprestador desligam o limiar |
| Kahneman e Tversky, "Prospect Theory", *Econometrica* (1979); Tversky e Kahneman, *Journal of Risk and Uncertainty* (1992) | A perda pesa mais que o ganho do mesmo tamanho: coeficiente de 2,25 em 1992 (uma meta-análise de 2024 dá perto de 2) | Assimetria: a confiança sobe com o ganho realizado e cai com a perda multiplicada por λ |
| Akerlof e Shiller, *Animal Spirits* (2009); Shiller, *Narrative Economics* (2019) | Cinco fatores: confiança, justiça, corrupção e má-fé, ilusão monetária, histórias; as narrativas se espalham como epidemia (Shiller usa o modelo epidêmico de Kermack e McKendrick) e movem decisões | A confiança se espalha entre mercados ligados (comércio, dívida, moeda) como contágio; a "história" é a crise anterior, que vacina por uma geração e depois é esquecida |
| Eichengreen e Sachs, "Exchange Rates and Economic Recovery in the 1930s" (1985); Eichengreen, *Golden Fetters* (1992) | O padrão-ouro transmitiu a deflação; quem saiu antes do ouro se recuperou antes | Regime monetário como correia de contágio (fase 4 liga o regime a `money::exchange_target`); sair do ouro é uma alavanca do jogador |

As referências estão aqui pelo mecanismo, não pelo texto. Os números citados adiante estão com a
fonte ao lado; o que for estimativa nossa está marcado.

## O modelo

### O estado novo

Por mercado (país; colônias seguem a metrópole), três confianças em milésimos, de −1000 (pânico) a
+1000 (euforia), 0 neutro:

| Confiança | De quem | Onde pesa |
|---|---|---|
| `investor` | dono do fundo de investimento (`Market::pool`): capitalistas e lucros retidos | taxa mínima de retorno (`monthly::hurdle`), quanto do fundo vira obra |
| `bank` | bancos (o crédito da poupança ociosa ao fundo, `BANK_LENDING`) | volume e custo do crédito ao investimento |
| `household` | famílias | poupança de precaução (`SAVE_RATE`), consumo, e o limiar da corrida bancária |

Mais um olhar de fora: a confiança **estrangeira** em cada devedor, que não é estado novo, é a
`investor` dos credores ponderada pelo que cada um empresta ao país, menos o prêmio dele. Ela
corta a compra estrangeira de títulos (`FOREIGN_ABSORB`) e é a "parada súbita" de 1982 e 1997.

E três estoques medidos, também por mercado:

- **Dívida privada** (`private_debt`): o que os bancos emprestaram ao fundo de investimento menos o
  que voltou. Hoje esse dinheiro passa da poupança ao fundo sem deixar rastro; passa a ser um
  empréstimo com juro (o do título mais um prêmio bancário) e prazo. Sem esse estoque não há
  Minsky nem Fisher. **Feito na fatia C2** (`econ::private_debt`, chave `private_debt`,
  desligada; save 72):
  - **Estoque.** Cresce com o empréstimo da semana (`BANK_LENDING`).
  - **Serviço.** O fundo paga por semana o juro do título mais 2 pontos e o principal (o estoque
    sobre 520 semanas, dez anos) aos poupadores, na proporção da poupança de cada um. O que o
    caixa não cobre vira atraso, somado ao estoque.
  - **Nominal.** A inflação corrói o estoque, e a deflação (até o piso de −10 %) o aumenta.
  - **Fonte dos números.** O prêmio e o prazo são valores de desenho
    (`data/economy/private_debt.ron`), para calibrar na C3.
  - **O que a C2 não faz.** Nada lê o estoque ainda. A fragilidade, o calote privado no
    fechamento e o crédito que encolhe são da C3.
- **Fragilidade** (0 a 1000): a parcela da dívida privada cujos níveis financiados rendem menos
  que o juro corrente do empréstimo. É a passagem de *hedge* a Ponzi, contada nível a nível com o
  lucro que a simulação já calcula (`week.rs`).
- **Memória da crise** (anos desde a última queda de confiança acima de 400): a "vacina" de
  Akerlof e Shiller. Logo depois de uma crise o teto de euforia é baixo; ele sobe à medida que a
  memória envelhece.

O custo é de 7 números por mercado, 83 mercados: nada no orçamento do tick.

### A dinâmica: sobe devagar, cai de uma vez

Todo mês, para cada confiança:

1. **Sinal medido.** Ganho ou perda realizada no mês, contra a tendência de dois anos que a 3c já
   guarda: para o investidor, o lucro do fundo e a utilização das fábricas; para o banco, as
   quebras (níveis fechados por prejuízo com dívida) e o calote privado; para as famílias, o
   desemprego, a queda de renda e as quebras de banco.
2. **Calmaria.** Com sinal positivo, a confiança anda 1/36 da distância até o teto (anos para
   encher). O teto é `memória × crescimento recente`: depois de uma geração sem crise e com
   crescimento acima da tendência, a euforia pode chegar perto de +1000. Os números (1/36, a
   meia-vida da memória de cerca de 15 anos) são estimativa nossa, para calibrar contra os alvos
   abaixo.
3. **Perda.** Com sinal negativo, o passo é `λ × perda × (1 + fragilidade)`, com λ = 2,25 (o
   coeficiente de Tversky e Kahneman, 1992) e sem a amortização de 1/36: a queda é na hora.
4. **Limiar de pânico.** Se a perda do mês passa de `limiar = base × (1 − fragilidade)`, a
   confiança cai de uma vez para `−λ × fragilidade` (um degrau, não uma rampa). Fragilidade alta
   faz uma perda pequena disparar o pânico: é o ponto Minsky. O limiar é determinístico: a mesma
   perda, no mesmo estado, dá o mesmo pânico.
5. **Recuperação.** Da confiança negativa de volta a zero, o passo é de 1/60 por mês com sinal
   positivo (cinco anos; estimativa para calibrar com a duração média das crises sistêmicas, mais
   abaixo). Política encurta: ver "O que o jogador pode fazer".

Não há sorteio em nenhum passo. O ciclo não precisa de choque externo: na calmaria a confiança
sobe, a taxa mínima cai, a obra cresce, a utilização passa da tendência, o banco central de Taylor
sobe o juro (já faz isso, `money.rs`), o juro corrente passa do retorno de parte dos níveis
financiados, a fragilidade aparece, e a primeira perda acima do limiar dispara a queda. O aperto
de 1928 do Federal Reserve e a euforia de 1927–29 são exatamente este caminho.

### Onde a confiança entra no que já existe

Todos os efeitos são multiplicadores sobre regras da 3c; com confiança 0 o jogo de hoje não muda.

| Regra existente | Hoje | Com confiança |
|---|---|---|
| `monthly::hurdle` | max(5 %, juro real + 2 pontos), teto 25 % | `+ prêmio de medo`: até +8 pontos com `investor` = −1000; até −2 pontos com euforia (o investidor aceita projeto pior). A obra privada para em pânico mesmo com juro zero: os espíritos animais de Keynes |
| `BANK_LENDING` (2 % por semana da poupança ociosa ao fundo) | fixo | vezes `(1 + bank/1000)`, de zero (crédito congelado, Bernanke) a 4 % em euforia; o juro do empréstimo privado soma um prêmio que sobe com o medo e com a fragilidade |
| `SAVE_RATE` por profissão (`week.rs`) | fixo | `+ poupança de precaução`: até +10 pontos com `household` em pânico. O consumo cai, a utilização cai, o lucro cai: a demanda que some na Depressão |
| `premium` (`money.rs`) | dívida, inflação, moeda estrangeira, calote | `+ prêmio de medo` dos credores: a confiança estrangeira negativa soma até 6 pontos, e com ela o juro do título e a fuga de capital pelo câmbio (`exchange_target` já enfraquece a moeda 3 % por ponto de prêmio) |
| `FOREIGN_ABSORB` (0,5 % por semana da poupança ociosa de fora) | fixo | vezes a confiança estrangeira (de zero a 1,5 vez): a parada súbita |
| Fechamento de nível com prejuízo (13 semanas) | fecha o nível | o nível financiado com dívida privada, ao fechar, vira **calote privado**: o banco perde, a `bank` cai, o crédito encolhe. É o canal de Fisher e Bernanke |
| Deflação (`Money::inflation`, piso −10 %) | corrói nada; a dívida privada não existe | a dívida privada é nominal: com deflação, o peso real sobe e a fragilidade também |

### Corrida bancária

- Se `household` cai abaixo de −600 e o país **não** tem seguro de depósito (lei nova no grupo de
  bem-estar ou finanças; nos Estados Unidos, o FDIC da lei bancária de 1933) e o banco central **não** age como
  emprestador de última instância, abre-se a corrida.
- Na corrida, as famílias tiram 2 % por semana da poupança ociosa do sistema e a guardam parada
  (entesouramento): ela não compra título nem vira crédito. Os bancos chamam o crédito
  (`private_debt` cai à força), os níveis financiados que não pagam fecham, e uma parcela dos
  depósitos some com os bancos que quebram. Números de partida, para calibrar: estimativa nossa.
- A corrida para quando `household` volta acima de −300 ou quando o banco central empresta aos
  bancos (comando do jogador ou regra histórica, ver abaixo).

### Contágio

A confiança de um mercado puxa a dos outros pelo que os liga, com pesos medidos, uma vez por mês:

- **Comércio:** a queda de demanda já chega pelo comércio mundial; o que muda é que a perda
  realizada pelo exportador conta como sinal negativo na confiança dele (o café de 1929 no Brasil).
- **Dívida:** o credor em pânico chama o crédito externo (a poupança estrangeira para de comprar e,
  na fase 4, os empréstimos curtos vencem): 1931 na Europa Central,
  1982 na América Latina, 1997 na Ásia.
- **Regime monetário (fase 4):** no padrão-ouro, o país que perde reservas tem de subir o juro e
  aceitar a deflação para defender a paridade; a deflação aumenta a dívida real (Fisher) e a
  confiança cai. A correia corta quando o país sai do ouro: a moeda deprecia, o juro cai, a
  deflação para. É o resultado de Eichengreen e Sachs: o mapa da recuperação dos anos 1930 segue a
  data de saída do ouro. Com câmbio atrelado (fase 4), a defesa da paridade contra a fuga de
  capital é o mesmo canal em 1997.
- **Narrativa:** um peso pequeno para a confiança média do mundo ponderada pelo PIB (a "história"
  de Shiller). Sem ele, um pânico em Nova York não chega a Londres no mesmo mês, e chegou.

### Causa visível: "Por que o mercado está com medo"

O painel do país lista, para cada confiança, os termos do último mês, como `Politics::terms` faz
para a postura dos grupos:

```text
Investidores −620 (pânico desde março de 1930)
  perda realizada no mês     −180   lucro do fundo 22 % abaixo da tendência
  fragilidade                 ×1,6  38 % da dívida privada não paga o juro
  contágio: Estados Unidos   −90    peso 0,30 (comércio 0,12, dívida 0,18)
  padrão-ouro                −40    reservas caíram 15 % em 6 meses
  memória da crise           teto +350 (última crise há 4 anos)
Efeito: taxa mínima de retorno 13,4 % (sem medo: 6,1 %); crédito bancário 0,6 % por semana
```

Tudo inteiro em milésimos, sem ponto flutuante e sem sorteio, como a política.

## O que o jogador pode fazer

| Alavanca | Onde está | Efeito |
|---|---|---|
| Emprestador de última instância | comando novo no banco central (`SetLenderOfLastResort`) ou regra da autonomia | interrompe a corrida; a `bank` para de cair; custo: crédito do banco central (inflação depois) |
| Seguro de depósito | lei nova (grupo financeiro) | desliga o limiar da corrida; custo: risco moral (a fragilidade sobe mais rápido na calmaria) |
| Sair do ouro, desvalorizar | comando de regime monetário (fase 4) | corta a correia de deflação e o juro de defesa; custo: prêmio de risco e confiança estrangeira no curto prazo |
| Juro (já existe: `SetPolicyRate`) | banco central | juro baixo na alta alimenta a euforia; juro alto no pânico aprofunda Fisher |
| Gasto público (já existe: obra pública, regra de déficit) | orçamento | segura a utilização e o sinal das famílias; custo: dívida, prêmio |
| Controle de capital | lei `screened_capital` e afins (já no catálogo) | corta a parada súbita; custo: menos poupança estrangeira na calmaria |
| Regulação bancária | lei nova ou efeito no grupo financeiro | teto de alavancagem: a fragilidade sobe mais devagar; custo: menos crescimento na calmaria |
| Agravar | apertar o juro e cortar gasto no pânico, ficar no ouro, deixar banco quebrar | o caminho de 1930–32 nos Estados Unidos e na Alemanha |

A IA de país (fase 6) escolhe essas alavancas pela regra histórica do seu tempo: até os anos 1930
o banco central defende o ouro e não socorre; a lição de 1933 entra como **aprendizado medido**
(a memória da crise muda a regra do banco central para emprestador de última instância), não como
data.

## Alvos de calibração

Para o placar histórico (`tools/history/`, `docs/history.pt-BR.md`). O primeiro placar põe
"sem ciclo nem guerra" como a terceira causa dos desvios (peso 0,59): na Depressão o Ocidente de
colonização europeia cresce +5,5 % ao ano simulado contra −9,1 % real. Este sistema é a resposta
a essa causa, junto com a guerra (fase 5). Cada alvo diz o que a rodada sem
jogador tem de produzir, com a fonte do número histórico. A regra do placar: o modelo acerta a
**ordem de grandeza e o mapa** (quem caiu mais, quem saiu antes), não o número exato.

Fontes: Romer, verbete "Great Depression" da Britannica (2003), tabela de produção industrial;
NBER, datas de ciclo dos EUA; Federal Reserve History (ensaios sobre o choque do petróleo de
1973–74, a crise da dívida latino-americana e a Grande Recessão); van Wincoop e Yi, *Economic
Policy Review* do Fed de Nova York (2000); FMI, *World Economic Outlook* (atualização de julho de
2010); Reinhart e Rogoff, "The Aftermath of Financial Crises", *AER Papers and Proceedings* (2009);
FDIC, história do seguro de depósito.

### 1929–33: a Depressão

Queda da produção industrial do pico ao fundo (Romer, tabela 2):

| País | Queda | Leitura para o modelo |
|---|---|---|
| Estados Unidos | 46,8 % | origem: euforia, aperto de 1928, corrida bancária sem emprestador |
| Polônia | 46,6 % | |
| Canadá | 42,4 % | comércio com os EUA |
| Alemanha | 41,8 % | dívida externa curta, parada súbita de 1931, deflação de Brüning |
| Tchecoslováquia | 40,4 % | |
| Países Baixos | 37,4 % | |
| Itália | 33,0 % | |
| França | 31,3 % | fica no ouro até setembro de 1936 (Acordo Tripartite) |
| Bélgica | 30,6 % | |
| Argentina | 17,0 % | desvaloriza desde 1929 |
| Dinamarca | 16,5 % | |
| Reino Unido | 16,2 % | sai do ouro em 21 de setembro de 1931 |
| Suécia | 10,3 % | |
| Japão | 8,5 % | sai do ouro em dezembro de 1931 |
| Brasil | 7,0 % | desvaloriza desde 1929 |

- **Estados Unidos, do pico ao fundo:** PIB real −30 %, preços no atacado −33 %, oferta de moeda
  −31 % (Romer); ciclo de agosto de 1929 a março de 1933, 43 meses (NBER); cerca de 9 mil bancos
  suspensos de 1930 a 1933 (FDIC); desemprego acima de 20 % no pico (Romer). O PIB volta ao nível
  de 1929 em 1936–37 e à tendência só em 1942 (Romer).
- **Regra do placar:** a ordem das quedas (EUA, Alemanha e Polônia no alto, França perto; Reino Unido,
  Suécia, Dinamarca, Japão e América Latina embaixo) e a correlação com a data de saída do ouro valem
  mais que o número. Alvo proposto: correlação de postos acima de 0,6 entre a queda simulada e a
  histórica nos 15 países; EUA e Alemanha entre −30 % e −55 % de produção industrial; crise
  iniciada entre 1928 e 1931. Os limites são proposta nossa.
- PIB real por país fora dos EUA (Maddison) ainda não conferido: entra quando o placar tiver a
  série.

### 1973–75: o primeiro choque do petróleo

- Petróleo de US$ 2,90 o barril antes do embargo a US$ 11,65 em janeiro de 1974 (Federal Reserve
  History). Recessão dos EUA de novembro de 1973 a março de 1975, 16 meses (NBER).
- **Para o modelo:** choque de preço real (o mercado já faz), mais a perda realizada dos
  importadores entrando na confiança; com euforia baixa (a memória de 1929 já velha, mas Bretton
  Woods acabando) a queda é moderada. Alvo: recessão nos importadores grandes entre 1973 e 1975,
  rasa, sem corrida bancária; inflação alta ao mesmo tempo (a 3c já soma o índice de preços).
  Profundidade do PIB a conferir.

### 1980–82: a dívida latino-americana

- Juro do Federal Reserve em média de 19,1 % em junho de 1981; recessão dos EUA de julho de 1981 a
  novembro de 1982 (NBER). Em agosto de 1982 o México avisa que não paga uma dívida de cerca de
  US$ 80 bilhões; 16 países latino-americanos reescalonam (Federal Reserve History).
- PIB per capita da América Latina na década: as fontes divergem (cerca de −8 % em Cardoso e
  Fishlow, 1992); a série da CEPAL ainda não foi conferida.
- **Para o modelo:** é o caso da confiança estrangeira: dívida em dólar acumulada nos anos 1970
  (poupança dos exportadores de petróleo emprestada), juro mundial sobe, a confiança dos credores
  cai, parada súbita, calote (a 3c já tem calote e o pecado original). Alvo: calote de México,
  Brasil e Argentina entre 1981 e 1984, uma década de renda per capita parada ou em queda.

### 1997–98: a crise asiática

- O baht flutua em 2 de julho de 1997 e vai de cerca de 25 a 55 por dólar (Banco da Tailândia).
- PIB de 1998 (van Wincoop e Yi): Coreia −5,8 %, Malásia −7,5 %, Indonésia e Tailândia pior que
  −10 %. Outras revisões dão a Indonésia perto de −13 %.
- **Para o modelo:** câmbio atrelado (fase 4) com dívida externa curta em dólar; a primeira
  desvalorização é perda realizada dos credores, que puxam a confiança nos vizinhos pelo peso da
  dívida (contágio sem comércio forte entre eles). Alvo: queda de 5 % a 15 % do PIB em um ano em
  três ou mais economias do Leste Asiático com câmbio atrelado e dívida curta; recuperação em dois
  a três anos.

### 2007–09: a Grande Recessão

- EUA: PIB real −4,3 % do quarto trimestre de 2007 ao segundo de 2009, desemprego de 5 % a 10 %
  (Federal Reserve History); ciclo de dezembro de 2007 a junho de 2009, 18 meses (NBER). PIB
  mundial −0,6 % em 2009 (FMI, julho de 2010).
- **Para o modelo:** euforia longa (memória de 1929 apagada, banco autônomo de juro baixo),
  fragilidade alta no crédito privado, pânico bancário contido por emprestador de última instância
  e seguro de depósito. A diferença para 1929 tem de sair das alavancas que existem em 2008 e não
  em 1929. Alvo: queda de 3 % a 6 % nos EUA, não de 30 %; se a rodada sem jogador der 1929 em 2008,
  o modelo erra a política, não a confiança.

### A média das crises bancárias sistêmicas

Reinhart e Rogoff (2009): produto cai 9 % ou mais do pico ao fundo; ações −55 % em cerca de três
anos e meio; imóveis −35 % em seis anos; dívida pública real +86 %. Serve de alvo para o conjunto
das crises que a rodada produzir, não para uma só. O jogo não tem preço de ações nem de imóveis: o
alvo que vale é o do produto e o da dívida pública.

## Desempenho e determinismo

- Cadência mensal, 7 números por mercado, contágio sobre uma matriz 83 × 83 de pesos recalculada
  uma vez por ano. Custo desprezível ao lado do mercado semanal.
- Entra no hash e no save (`#[serde(default)]`), como a 3c.
- Teste de regra (sem rodada longa): um mercado com fragilidade alta e uma perda pequena entra em
  pânico; o mesmo mercado com seguro de depósito e emprestador de última instância não tem
  corrida; dois mercados ligados por dívida contagiam na ordem certa; a mesma entrada dá o mesmo
  resultado com 1 e com 16 threads.

## O que pode ser adiantado barato

Guardar desde já, no `YearRecord` (e numa série mensal curta por mercado), o que a confiança vai
ler, para que a calibração tenha histórico quando o sistema entrar:

- lucro do fundo de investimento e fechamentos de nível por prejuízo;
- crédito dos bancos ao fundo (o fluxo que já existe) e o juro do título;
- utilização e índice de preços (já há a tendência; falta a série);
- desemprego por país;
- reservas e regime monetário, quando a fase 4 ligar.

São campos de leitura, sem efeito na simulação: não mudam o hash do que existe além dos campos
novos.

**Feito na fatia C1** (`econ::confidence_series`, `GameWorld::confidence_series`, save 71). Fora
do hash, como as séries da tela (`econ::series`): o hash de 10 anos é o do main. No dia do
investimento de cada mês (o dia 8), por mercado:

| Campo | O que é |
|---|---|
| `profit` | valor adicionado menos salários de todas as fábricas na última semana |
| `losing_levels` | níveis das fábricas que perderam dinheiro na última semana |
| `credit`, `pool` | crédito do banco central aos bancos, que vai para o fundo (`Money::credit`), e o caixa do fundo. O empréstimo dos bancos ao fundo (`BANK_LENDING`) é um fluxo sem estoque até a C2 (`private_debt`) |
| `bond_rate`, `policy_rate` | juro do título e taxa do banco central |
| `utilization` | uso da capacidade das fábricas, ponderado pelos níveis (0–1) |
| `price_level` | nível de preços ao consumidor |
| `unemployment` | parte ociosa da força de trabalho (0–1) |
| `reserves` | ouro e divisas em reserva (zero com `payments_settle` desligada) |

Os últimos 24 meses ficam em `months`. Em `years` fica uma linha por mercado e ano: a leitura de
janeiro e os níveis fechados por prejuízo no ano que terminou (`closed_levels`). O
`bf-bench --game --confidence-out PATH` grava tudo em JSON, com as tags. O regime monetário entra
quando houver regra que o leia (o padrão-ouro está em `econ::gold`).

## C3: o que entrou

Módulo `econ::confidence`, chave `confidence` (desligada), números em
`data/economy/confidence.ron`. Só o λ = 2,25 tem fonte (Tversky e Kahneman, 1992); o resto são os
valores de desenho deste documento, ou nossos onde o documento não dá número (marcados no arquivo).
Save 73.

- **Estado por mercado.** As três confianças, a fragilidade, as tendências de dois anos do lucro
  e do desemprego, o ano da última crise (começa em 1921), a corrida, o seguro de depósito, o
  emprestador de última instância, o calote do mês e os efeitos.
- **Quando roda.** Todo dia 1º, antes do investimento do dia 8.
- **Sinais.**
  - Investidores: o lucro das fábricas contra a tendência.
  - Bancos: o calote privado vezes a alavancagem (10), mais metade da perda dos investidores.
  - Famílias: o desemprego acima da tendência, mais 200 quando os bancos estão em pânico.
  - Mês sem perda é calmaria.
- **Fragilidade.** A parcela dos níveis cujo lucro da semana não paga a sua parte do juro da
  dívida privada (zero sem `private_debt`).
- **Calote privado.** O nível que fecha por prejuízo leva a sua parte do estoque da dívida
  privada (a parte dos níveis do mercado); o que some é a perda dos bancos.
- **Pânico, corrida e lição.**
  - A corrida abre com as famílias abaixo de −600, sem seguro de depósito nem emprestador.
  - Na corrida, os bancos não emprestam ao fundo, as famílias não compram título e 0,2 % por
    semana dos depósitos parados some.
  - A corrida fecha acima de −300.
  - A corrida que termina deixa o banco central como emprestador (a memória da crise muda a
    regra, sem data; decisão 5).
- **Contágio.** Usa os valores do mês anterior.
  - O pânico do credor puxa o devedor pelo peso de 300 por mil, com a parcela da dívida do
    devedor que é dele.
  - O pânico do devedor puxa o credor pela metade desse peso.
  - A média mundial pesada pelo PIB puxa todos por 50 por mil.
  - As dívidas são as entre Estados (`treaty::Ledger`) e os créditos privados (`econ::capital`).
- **Efeitos.** Ficam em `Market::confidence`, fora do save; são copiados na carga, como as
  alavancas.
  - Taxa mínima: até +8 pontos em pânico, até −2 em euforia.
  - Crédito do banco: de 0 a 2 vezes.
  - Compra de título pelas famílias: 0 na corrida.
  - Poupança emprestada ao exterior: de 0 a 1,5 vez.
  - Poupança de precaução: até +10 pontos.
- **Tendência do lucro (correção de 2026-12-04).** A tendência do lucro começa no primeiro mês
  com lucro. Antes ela nascia zero, porque a confiança roda em 1º de janeiro de 1925, antes da
  primeira semana. Assim, todo lucro lia-se como ganho por anos: até 1929 uma queda só contava
  como perda acima de 14 %.
  - **Efeito no perfil cheio de 101 anos (medido):** os investidores entram em pânico na janela de
    1927 a 1930. Alemanha em outubro de 1927, França em abril de 1928, Reino Unido em agosto de
    1928, EUA em outubro de 1928, Itália e Argentina em junho de 1929, Japão, China, Raj e URSS em
    maio de 1930.
  - **O que ainda falta:** a queda não vem. O PIB por habitante dos países de colonização europeia
    cresce 3,0 % ao ano de 1929 a 1933, contra −9,1 % no real (placar). Faltam o choque e a
    dívida.
  - **Ruído da largada:** Canadá, México, Brasil, Austrália, Bélgica, Espanha, Suécia, Países
    Baixos, Polônia e Dinamarca entram em pânico no fim de 1925 e no começo de 1926, quando o lucro
    cai da semente. Sete deles têm corrida bancária de novembro de 1926 a março de 1927.
- **Testes de regra** (`crates/bf-sim/tests/confidence.rs`):
  - fragilidade alta e perda pequena dão pânico;
  - seguro e emprestador cortam a corrida;
  - o contágio chega primeiro ao devedor;
  - 1 e 16 threads no `bf-bench --check-determinism`.
- **Falta.**
  - ~~O seguro de depósito ainda não tem como ser ligado no jogo~~: entrou com a C3a, atrás de
    `banking_law` (seção "C3a: a lei de garantia de depósitos").
  - O comando do emprestador (`SetLenderOfLastResort`) também falta.
  - O banco que chama o crédito na corrida.
  - O teto que depende do crescimento recente.
  - O contágio pelo comércio fica implícito: a perda do exportador já aparece no lucro.

## C3a: a lei de garantia de depósitos (decisão do dono, 2026-12-04)

O dono decidiu o recomendado: um grupo de leis bancárias com a garantia de depósitos, em fatia
própria, desligado em todo país no início. Fica atrás da chave `banking_law`. Sem ela, o grupo, as
leis e o movimento saem do catálogo, no jogo e na tela de leis, e a hash padrão é a do main.

- **O grupo `banking`** fica em `data/politics/laws.ron`, na categoria Economia, depois de todos os
  outros grupos, para os outros não mudarem de lugar. Tem duas leis:
  - `uninsured_deposits`: em 1925, todo país começa com ela, a primeira do grupo
    (`first_by_default`). A garantia americana, a FDIC, é de 1933.
  - `deposit_insurance`: o efeito novo `deposit_insurance` (Dinheiro).
- **O efeito:** a confiança (`ConfidenceMonth`) lê a lei em vigor de cada país todo mês e marca
  `insured`. Um país garantido não abre corrida, e a corrida em curso acaba. Não entrou campo novo
  em `LawEffects`, então o formato do save não muda.
- **O jogador** muda a lei pelo `SetLaw`, como as outras; não há comando novo. A lei aparece na
  tela de leis, grupo Bancos. O que falta na tela está anotado no `ui-refinement.pt-BR.md`.
- **A IA** muda a lei pelo movimento `deposit_guarantee`:
  - recruta escriturários, profissionais liberais, engenheiros, operários qualificados e, menos,
    os não qualificados;
  - cresce enquanto o indicador novo `bank_fear` (o quanto a confiança das famílias nos bancos
    está abaixo de zero) passa de 300; a corrida abre em 600;
  - os interesses: profissionais liberais +2, operários +1, empresariado −1.
  - Crescimento de 250 por mil ao ano com a causa cheia e meia-vida de 20 anos: **valores de
    desenho**.
- **Duas causas descartadas (medido):**
  - Queda do PIB junto com desemprego dos recrutados de pelo menos 10 %: o movimento não
    apareceu nos países sondados, e em 101 anos só San Marino, Liechtenstein e Andorra adotaram
    a lei.
  - Só a queda do PIB (`gdp_growth` no máximo 0): o indicador lê 0 também sem histórico, e a
    primeira leva de adoções veio em 1º de janeiro de 1925 (82 adoções no total).

Medido no perfil cheio com `banking_law`, 101 anos, contra o main:
- **Hashes:** a padrão de 10 anos é a mesma, `71d55cda…`. O perfil cheio com a chave é
  determinístico entre números de fios, e o save e o reload batem.
- **Quem adota:** 84 mudanças para a garantia.
  - Os EUA adotam em 1934; o apoio ao movimento é de 85 por mil em janeiro de 1934.
  - A Alemanha adota em 1958, o Japão em 1940 e a Itália em 1937.
  - 33 países adotam de 1926 a 1929. A confiança das famílias cai cedo demais em vários
    mercados, o que o estudo abaixo já mostra.
- **Economia:** a garantia muda pouco aqui, porque a corrida não abriu nos EUA de 1929 a 1933
  (`run false` em todas as sondagens de julho).
  - PIB dos EUA 1929→33: +16,9 % contra +15,6 %.
  - Placar de 2025: PIB mundial de 81,9 contra 80,5 trilhões. Erro do PIB per capita
    0,53 / 1,04 / 0,78 contra 0,52 / 0,94 / 0,69; correlação de postos 0,60 contra 0,62 (uma
    amostra de cada).

## Por que 1929 não chega à confiança (estudo C2/C3, 2026-12-04)

Estudo, sem mudar padrão nem calibrar.
- **Sonda:** `bf-bench --probe USA,GBR,GER@1925-1933` imprime uma linha por mês e por país com o
  que a confiança lê e o que dela sai. Só lê o mundo; não muda a simulação.
- **Rodadas:**
  - o perfil cheio (65 chaves, com `private_debt` e `confidence`), 9 anos, 2 threads;
  - o mesmo perfil com `payments_settle` e `gold_standard`.
- **Saídas:** `target/c23/{full2,gold}.txt` no worktree `bf-wt-fn4`. `target/c23/parse.py` monta as
  tabelas em `target/c23/table_c23.txt`.
- **O que é medido:** as tabelas e os itens marcados "medido".
- **O que é conta minha:** os itens marcados assim.

### A corrente, de janeiro de 1925 a julho de 1933 (perfil cheio, EUA, medido)

| mês | lucro sobre a tendência | perdas (investidor, banco, família) | confiança (i/b/f) | fragilidade | desemprego / tendência | dívida privada / PIB | fundo / PIB | preços (1925 = 100) | inflação | juro do BC | título | utilização | poupança / PIB | poupança ociosa / PIB |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1925-01 | — | 0, 0, 0 | 5/5/5 | 0 | 0,228 / 0,228 | 0,0000 | 0,170 | 100,0 | 0,00 | 2,00 | 4,50 | 1,000 | 0,089 | 0,0000 |
| 1927-01 | 1,56 | −594, 0, −48 | 111/111/92 | 18 | 0,211 / 0,222 | 0,0002 | 0,126 | 103,2 | 1,97 | 1,86 | 2,91 | 0,939 | 0,200 | 0,0000 |
| 1928-07 | 1,23 | −241, 0, −60 | 179/179/167 | 24 | 0,193 / 0,207 | 0,0001 | 0,100 | 105,7 | 1,43 | 1,76 | 2,60 | 0,931 | 0,276 | 0,0000 |
| 1929-07 | 1,16 | −168, 0, −76 | 218/218/210 | 27 | 0,177 / 0,195 | 0,0002 | 0,078 | 107,0 | 1,33 | 3,01 | 3,17 | 0,933 | 0,309 | 0,0001 |
| 1930-07 | 1,12 | −121, 0, −84 | 254/254/248 | 27 | 0,163 / 0,183 | 0,0006 | 0,075 | 108,0 | 0,57 | 1,95 | 2,26 | 0,922 | 0,332 | 0,0006 |
| 1931-07 | 1,03 | −36, 0, −84 | 290/290/284 | 30 | 0,151 / 0,171 | 0,0021 | 0,074 | 108,6 | −0,13 | 0,00 | 0,93 | 0,896 | 0,349 | 0,0066 |
| 1932-07 | 1,08 | −85, 0, −12 | 320/320/136 | 31 | 0,162 / 0,165 | 0,0056 | 0,096 | 108,3 | 0,63 | 0,00 | 1,31 | 0,827 | 0,376 | 0,0085 |
| 1933-07 | 1,10 | −107, 0, 4 | 347/347/25 | 34 | 0,166 / 0,165 | 0,0113 | 0,104 | 108,3 | 0,09 | 1,09 | 1,58 | 0,872 | 0,425 | 0,0066 |

- **Unidades:** a perda é por mil, e um valor negativo é ganho. A fragilidade é por mil dos níveis.
  O desemprego é a fração da força de trabalho de todas as profissões (`gold::unemployment`).
  Juros e inflação estão em % ao ano.
- **PIB do ano dos EUA no jogo:** 1,43 trilhão em 1929 e 1,59 trilhão em 1932 (+11 %). No real o
  PIB caiu 30 % e os preços 33 % do pico ao fundo (Romer, na seção "1929–33" acima).
- **O Reino Unido e a Alemanha** seguem o mesmo desenho (`target/c23/table_c23.txt`). O lucro fica
  de 6 % a 16 % acima da tendência de 1929 a 1933, o desemprego cai todo mês e a perda do
  investidor nunca passa de zero. A dívida privada fica abaixo de 0,05 % do PIB. A fragilidade fica
  em 6 % no Reino Unido e em 2 % na Alemanha.
- **Com o padrão-ouro** (`payments_settle` e `gold_standard`) o desenho é o mesmo. O juro do BC
  americano sobe de 2,45 % em 1928 para 3,92 % em 1929 e 4,12 % em 1930. Os preços seguem subindo
  até 1932, de 1 % a 2 % ao ano, e as perdas do investidor ficam negativas.

### Onde a corrente se quebra

Do choque aos medidores, elo por elo:

1. **Não há choque (medido).** De 1927 a 1933, nos três países e nas duas rodadas:
   - o lucro das fábricas sobe;
   - o PIB do ano sobe;
   - o desemprego cai;
   - os preços sobem devagar.
   A economia simulada não tem a contração de 1929–33. Mesmo com medidores perfeitos, não haveria
   o que ler.
2. **O ciclo de Minsky não fecha (medido, com a causa como conta minha).** O desenho espera esta
   sequência: euforia, mais obra, utilização acima da tendência, aperto de Taylor, juro acima do
   retorno, fragilidade, queda. No jogo:
   - a utilização cai de 1,00 em 1925 para 0,93 em 1929 e 0,83 em 1932: nunca há boom;
   - o juro do BC fica entre 0 % e 3 % (sem ouro) ou entre 2,5 % e 4,1 % (com ouro);
   - a fragilidade fica entre 2 % e 6 % porque não há dívida privada (C2, abaixo).
   Sem dívida, o juro não tem sobre o que agir. Conta minha: o aperto de 1928–29 só produz Minsky
   com um estoque de dívida que os juros mais altos tornem caro.
3. **O sinal do investidor nasce errado (medido; defeito do primeiro mês).** A tendência do lucro é
   uma média exponencial de 24 meses que começa com o lucro do primeiro mês. A confiança roda no
   dia 1º de janeiro de 1925, antes da primeira semana. O lucro lido é zero e a tendência nasce
   zero. Ela só alcança o lucro devagar:
   - o lucro fica 4,7 vezes acima da tendência em julho de 1925, 1,17 em janeiro de 1929 e 1,03
     em julho de 1931;
   - por isso, uma queda de lucro lê-se como ganho até passar de 79 % (julho de 1925), de 14 %
     (janeiro de 1929) ou de 3 % (julho de 1931).
   É um defeito da semente da C3, não um parâmetro. A correção seria começar a tendência no
   primeiro mês com lucro, atrás da chave `confidence`, com o hash padrão neutro. Ela muda o hash
   do perfil cheio. Não fiz: muda a referência de todos os threads. Mesmo corrigido, não haveria
   crise, porque o lucro sobe (elo 1).
4. **O banco nunca perde (medido).** A perda do banco é o calote privado vezes 10 mais metade da
   perda do investidor. Sem dívida, não há calote, e a perda do investidor é negativa. A confiança
   do banco é igual à do investidor em todos os meses.
5. **A família ganha com o desemprego que cai (medido).** O desemprego cai mais rápido que a
   tendência. Os níveis são altos (22,8 % nos EUA, 44,7 % no Reino Unido e 18,9 % na Alemanha em
   1925) porque contam como desempregado quem não tem emprego em todas as profissões. A queda vem
   da absorção dessa reserva. Conta minha: parece muito acima do desemprego medido da época. O
   número real com fonte fica para a calibração.
6. **O teto da calmaria leva a confiança a +333 em 1933 (medido).** Com a última crise em 1921 e a
   meia-vida de 15 anos, o teto em 1933 é 1000 × 12/27 = 444. A confiança sobe 1/36 da distância
   por mês. O "+251 em julho de 1930" que a tela mostrou é este caminho.

### C2: por que a dívida privada começa perto de zero

**É o desenho, junto com a semente (medido).**
- **A semente** põe o dinheiro de antes de 1925 no fundo de investimento, sem dívida contra ele: o
  fundo é 17 % do PIB nos EUA, 14 % no Reino Unido e 13 % na Alemanha em janeiro de 1925, e a
  dívida privada é zero. O estoque não tem valor inicial em nenhum país
  (`PrivateDebtState::default`).
- **O desenho** só empresta ao fundo a poupança ociosa: a que passa de 26 semanas de renda
  (`BUFFER_WEEKS`), 2 % por semana (`BANK_LENDING`). A poupança das famílias começa em 9 % do PIB e
  chega a 31 % em 1929 nos EUA. Isso fica abaixo de meio ano de renda, e a poupança ociosa é zero
  ou perto disso até 1931:
  - EUA: de 0,0000 a 0,0001 do PIB de 1926 a 1929;
  - Reino Unido e Alemanha: 0,0000 a 0,0002 do PIB em todos os anos.
  O estoque de US$ 0,2 bilhão (0,02 % do PIB) em 1927 vem dos primeiros meses de 1925.
- **Depois de 1931**, nos EUA, a poupança passa do colchão e o estoque cresce: 1,1 % do PIB em
  1933.

**O que falta para consertar (conta minha; não consertei).** Começar o estoque do zero é coerente
com o desenho, mas não com 1925. O conserto natural seria uma dívida privada inicial por país,
atrás da chave `private_debt`, com o hash padrão neutro. Ele pede um número com fonte para cada
país em 1925: crédito bancário ao setor privado não financeiro sobre o PIB. A base que conheço é a
Macrohistory Database de Jordà, Schularick e Taylor, com 17 países desde 1870. Antes de usar, é
preciso conferir a licença (o caso do COW) e a página do artigo de referência. Não pus número
nenhum. Mesmo com o estoque inicial:
- o colchão de 26 semanas segura o empréstimo novo;
- o estoque se paga em dez anos (`term_weeks`).
Se o estoque deve se renovar, esse prazo e o colchão também entram na calibração.

### DV1: a dívida privada de 1925 (decisão do dono, 2026-12-04)

O dono decidiu o recomendado: com `private_debt` ligada, cada país começa 1925 com dívida privada,
um **valor de desenho** por renda por pessoa (`data/economy/private_debt.ron`, `start`).
- **A âncora são os EUA**, com fonte livre: *Historical Statistics of the United States, Colonial
  Times to 1970*, edição do bicentenário (US Census Bureau, 1975, domínio público).
  - A dívida privada líquida no fim de 1925 era de US$ 132,3 bilhões (série X 398, p. 989).
    Dela, US$ 72,7 bilhões eram das empresas (X 399) e US$ 59,6 bilhões de pessoas, fazendas e
    negócios não incorporados (X 402).
  - O PNB de 1925 foi de US$ 93,1 bilhões (série F 1, p. 224).
- **O estoque é do fundo de investimento**, que paga as fábricas. Por isso a âncora é a dívida das
  empresas: 72,7 / 93,1 = 0,781 do PIB (conta minha). A dívida das famílias e das fazendas (mais
  0,64 do PIB) não tem dono no modelo.
- **Os outros países** não têm fonte livre para 1925; a Macrohistory Database (Jordà, Schularick
  e Taylor) é CC BY-NC-SA e fica fora do repo. Cada um recebe a fatia da âncora vezes a sua renda
  por pessoa sobre a dos EUA, entre um décimo e o todo da fatia (desenho).

Medido no perfil cheio com `private_debt` e `confidence`, 10 anos, contra o main:

| país | dívida/PIB, jan. 1925 | jan. 1929 | jan. 1933 | PIB, 1927 | PIB, 1930 |
|---|---|---|---|---|---|
| EUA | 0,781 | 0,502 | 0,378 | −3,2 % | −7,7 % |
| Reino Unido | 0,574 | 0,367 | 0,213 | −2,0 % | −3,9 % |
| França | 0,464 | 0,277 | 0,166 | −1,4 % | −5,1 % |
| Alemanha | 0,393 | 0,242 | 0,146 | −1,6 % | −1,5 % |
| Japão | 0,238 | 0,139 | 0,083 | −0,5 % | −1,7 % |
| Índia | 0,078 | 0,045 | 0,025 | −0,3 % | −0,4 % |

- **O fundo paga em dia.** O atraso é zero em todas as sondagens (janeiro e julho) dos seis
  países. Nos EUA, o juro e o
  principal tiram do fundo de US$ 2,6 bilhões por semana em julho de 1925 a US$ 1,8 bilhão em janeiro de 1929. O fundo
  cai de US$ 223 bilhões em janeiro de 1925 para US$ 69 bilhões em janeiro de 1929, e o PIB fica
  até 8 % abaixo do main.
- **O estoque se paga sem se renovar.** O prazo de dez anos (`term_weeks`) e o colchão de 26
  semanas, que segura o empréstimo novo, levam a dívida dos EUA de 0,78 a 0,50 do PIB em 1929. Na
  fonte ela subiu: a das empresas foi de US$ 72,7 bilhões em 1925 para US$ 88,9 bilhões em 1929
  (X 399, p. 989). Prazo e colchão são da calibração.

Rodada de 101 anos no perfil cheio, main contra DV1 (medido, uma amostra de cada):
- **Utilização em julho, 1925–32:** nos EUA, até 4,5 pontos mais baixa de 1926 a 1930 (0,890
  contra 0,935 em 1929) e igual em 1932. No Reino Unido e na Alemanha, até 2,7 pontos mais baixa.
- **PIB da metrópole:** os EUA de 1929 ficam 7,6 % abaixo (1.358 contra 1.469 bilhões) e crescem
  mais até 1933 (+22,0 % contra +15,6 %). Reino Unido −2,9 % em 1929 (+16,8 % contra +15,0 % até
  1933); Alemanha −1,4 % (+11,9 % contra +10,7 %).
- **Placar de 2025:** PIB mundial de 80,5 para 93,0 trilhões, contra 133,4 da referência. O erro do
  PIB per capita vai de 0,52 / 0,94 / 0,69 para 0,53 / 0,95 / 0,73; a correlação de postos fica em
  0,62.
- **CPU do usuário:** 410 s no main, 521 s com DV1 (uma amostra de cada, máquina com outras
  rodadas).

### O que isto diz para a calibração (conta minha)

A ausência de 1929 não está num número da confiança. Está antes dela:
- a economia não tem boom (a utilização cai desde 1925);
- não tem dívida privada;
- não tem a queda de preços e de produção que a confiança deveria amplificar.
Forçar a crise pelos limiares da C3 daria pânico sem causa. Na ordem do processo, o que a etapa
de calibração pode olhar:
1. o primeiro mês da tendência (defeito, elo 3);
2. a dívida privada inicial com fonte (C2);
3. por que a utilização cai de 1925 a 1932 em vez de subir até 1929;
4. o desemprego de 1925 medido sobre todas as profissões.

## Por que a utilização cai de 1925 a 1932 (estudo, 2026-12-04)

Estudo, sem mudar padrão nem calibrar.
- **A pergunta:** a sonda de 1929 mostrou a utilização das fábricas caindo desde 1925, em vez de
  subir até um boom.
- **Sonda:** `bf-bench --probe` ganhou duas linhas por mês, só de leitura:
  - `probe-goods`: oferta e venda pelos preços da semana, demanda atendida, os bens com mais sobra
    e os com mais falta;
  - `probe-plants`: por tipo de fábrica, os níveis, a utilização e a venda do produto principal.
- **Rodada:** o perfil cheio, 9 anos, 2 threads.
- **Saídas:** `target/util/full.txt` no worktree `bf-wt-fn4`.

### A regra que decide a utilização

`settle_region` (`econ/week.rs`), por fábrica e por semana:
- com a venda do produto principal de 99 % ou mais, a utilização sobe 0,05;
- abaixo de 99 %, ela é multiplicada por `venda + 0,03`.
A venda de 97 % é o ponto parado. Acima dele, a utilização sobe; abaixo, cai.

**Conta minha:** a utilização tende para o nível em que a oferta passa a demanda em uns 3 %. Uma
utilização baixa mede capacidade sobrando contra a demanda; ela não é um defeito da regra.

### Medido: onde está a capacidade parada

Utilização média ponderada pelos níveis:

| país | 1925-01 | 1925-04 | 1927-07 | 1929-07 | 1931-07 | 1932-07 |
|---|---|---|---|---|---|---|
| EUA | 1,000 | 0,951 | 0,937 | 0,933 | 0,896 | 0,827 |
| Reino Unido | 1,000 | 0,990 | 0,982 | 0,951 | 0,933 | 0,944 |
| Alemanha | 1,000 | 0,966 | 0,957 | 0,920 | 0,907 | 0,915 |

A queda tem três partes:
1. **Na largada (medido).** A semente põe todas as fábricas com utilização 1. Nos EUA ela cai para
   0,95 já nos três primeiros meses. A capacidade parada de julho de 1925 está em fábricas cuja
   demanda nunca chegou perto da capacidade semeada:
   - fazenda leiteira: 1.462 níveis em 0,25 (49 % da capacidade parada);
   - poço de petróleo: 712 níveis em 0,15 (27 %);
   - armas, munição, estaleiro naval, artilharia e aviões militares em tempo de paz: de 0,10 a 0,22
     (21 %).
   A leiteira fica de 0,24 a 0,33 de 1925 a 1932. Na Alemanha, a leiteira é 80 % da capacidade
   parada em 1925, em 0,38.
2. **De 1926 a 1929, devagar (medido).** A capacidade parada dos EUA vai de 2.254 para 3.608
   níveis. Entram:
   - a fábrica de máquinas: 1.868 níveis em 0,77–0,80, com venda de 0,93–0,94;
   - as fazendas de milho e de grão: de 0,62 a 0,75;
   - a obra elétrica: 0,54.
   No Reino Unido entram a pesca (0,45), as máquinas (0,81) e o material ferroviário (0,57). Na
   Alemanha, as centrais telefônicas (0,78), as máquinas (0,73) e as minas de carvão (0,65).
   - **Conta minha:** os bens de capital (máquinas, ferramentas, material ferroviário) vendem para
     a construção. Quando a obra nova não cresce, eles sobram. Nas fazendas, a demanda de comida
     cresce mais devagar que a capacidade.
3. **Em 1931 e 1932, nos EUA, o setor de construção (medido).**
   - A construção encomendada sobe de 9,7 bilhões em julho de 1931 para 269 bilhões em julho de
     1932.
   - O setor de construção, com 5.996 níveis, cai de 0,81 para 0,34 de utilização, com venda de
     0,86. Faltam as ferramentas (só 11 % da demanda é atendida) e o material ferroviário (25 %).
   - A demanda atendida no país cai de 0,82 para 0,51.
   - **Conta minha:** o setor de construção não vende a obra porque ela não sai sem os insumos que
     faltam, e a utilização dele desce pela regra acima. Não segui mais fundo nesta rodada.

### Medido: falta ao mesmo tempo

A venda da oferta fica em 97 % a 99 %: quase tudo o que se faz se vende. A demanda atendida, de
1925 a 1931, fica em 64 % a 80 %. Faltam bens que não se compram de fora:

| bem | EUA 1929-07 (atendido) | Reino Unido 1929-07 | Alemanha 1929-07 |
|---|---|---|---|
| serviços | 72 % | 78 % | 79 % |
| finanças | 68 % | 77 % | 78 % |
| construção | 93 % | 88 % | 66 % |
| madeira | 82 % | 47 % | 39 % |

**Conta minha:** a economia do jogo tem, ao mesmo tempo, sobra de capacidade em fazendas, armas e
bens de capital, e falta de serviços, finanças e construção. A obra nova não chega a fechar essa
diferença. Por isso não há boom de utilização que o banco central de Taylor aperte.

**Limite da sonda:** a eletricidade e o transporte são bens locais (`local: true`), feitos e usados
em cada estado. A venda e a demanda atendida deles no mercado (0,00 e 0,01–0,02) não querem
dizer nada e ficam fora da leitura.

### O que isto diz para a calibração (conta minha)

- **A queda da largada é da semente.** A capacidade de 1925 não bate com a demanda de 1925 em
  leite, petróleo e armas.
- **A deriva de 1926 a 1929** é a falta de obra nova que use bens de capital, e a sobra nas
  fazendas.
- **Ordem de olhar:**
  1. a capacidade semeada contra a demanda de 1925 por bem;
  2. por que serviços, finanças e construção ficam em falta com o fundo de investimento cheio
     (17 % do PIB nos EUA em 1925);
  3. o gargalo de ferramentas e material ferroviário da construção dos EUA em 1931–32.

## A capacidade semeada e a falta de serviços (estudo, 2026-12-04)

Estudo, sem mudar o jogo.
- **As perguntas:**
  1. a capacidade semeada contra a demanda de 1925, bem por bem, nos 10 maiores mercados;
  2. por que serviços, finanças e construção ficam em falta com o fundo cheio;
  3. junto com a NLD1, quanto da falta de serviços vem da colônia somada à metrópole.
- **Sondas, só de leitura:**
  - `BF_SETUP_DEBUG` (variável que a semente já lia) ganhou duas linhas:
    - `block-good`, por bloco (metrópole ou colônias) e para serviços, finanças, construção,
      telecomunicações e madeira: a demanda, a oferta planejada e a oferta depois do corte por
      mão de obra (`k_other`);
    - `spend`, de `spending`: a parte das famílias e a parte do Estado.
  - `bf-bench --probe` ganhou:
    - `seed-good`: na primeira semana com oferta, cada bem de cada país sondado, com oferta,
      demanda, insumos das fábricas e compra do Estado;
    - `probe-invest`, por mês: as portas do investimento para os tipos que fazem serviços,
      finanças, construção, madeira e ferramentas; o fundo, o já prometido e a fila por tipo.
- **Rodadas:** o perfil cheio, 2 threads, 1925–1933, com os 10 maiores mercados pelo PIB de 1925
  (metrópole mais colônias): EUA, China, Reino Unido, Índia, França, Alemanha, URSS, Japão, Itália e
  Países Baixos.
- **Saídas:** `target/seed/` no worktree `bf-wt-fn4`.
- **Limite da sonda de investimento:** ela refaz a conta de `Investment` fora do jogo. Os métodos
  saem do calendário (sem a árvore de tecnologia). O salário é o pagamento médio do mercado.

### 1. A capacidade semeada contra a demanda da primeira semana (medido)

A leitura é a de 6 de janeiro de 1925, com as fábricas ainda na utilização da semente. O número é
`oferta / demanda − 1`, em %: positivo é sobra, negativo é falta. A oferta inclui o que entrou de
fora (`net_import` positivo). Ela não é a capacidade cheia: é a capacidade × a equipe × a
utilização da semente.

A coluna de origem diz de onde vem a capacidade de cada bem em `econ/setup.rs`:
- **fazenda:** a capacidade é a terra do bloco. A comida serve primeiro o próprio bloco e o resto
  vai pelo mundo.
- **mina:** a capacidade é a jazida. As partes do mundo seguem o peso de 1925 (`mines_1925`).
- **`tipo`:** o primeiro tipo de fábrica cujo primeiro método tem o bem como produto principal
  (`local_producer`). Ele é dimensionado para a demanda do bloco, que soma a demanda final e os
  insumos das fábricas.

| bem | USA | CHN | GBR | RAJ | FRA | GER | SOV | JAP | ITA | NLD | origem na semente |
|---|---|---|---|---|---|---|---|---|---|---|---|
| grain | +0 | -33 | -2 | -9 | +0 | +0 | +0 | -22 | +0 | -43 | fazenda: capacidade da terra, a comida do bloco primeiro, o resto pelo mundo (grain_farm) |
| maize | +0 | -16 | -22 | -2 | +0 | +0 | +0 | -22 | +0 | -19 | fazenda: capacidade da terra, a comida do bloco primeiro, o resto pelo mundo (maize_farm) |
| rice | +0 | -0 | -20 | +0 | -13 | -38 | -2 | -1 | +0 | +0 | fazenda: capacidade da terra, a comida do bloco primeiro, o resto pelo mundo (rice_paddy) |
| meat | +86 | +14 | +28 | +0 | +59 | +21 | +156 | +0 | +1 | +0 | fazenda: capacidade da terra, a comida do bloco primeiro, o resto pelo mundo (livestock_ranch, dairy_farm); também produto conjunto |
| dairy | +302 | +18 | +93 | +0 | +201 | +182 | +574 | +0 | +105 | +0 | fazenda: capacidade da terra, a comida do bloco primeiro, o resto pelo mundo (dairy_farm) |
| fish | -23 | -38 | +0 | -37 | +0 | -34 | +0 | +0 | -14 | +0 | fazenda: capacidade da terra, a comida do bloco primeiro, o resto pelo mundo (fishery) |
| fruit | +0 | +0 | -1 | +0 | -1 | -2 | -0 | +0 | +0 | +0 | fazenda: capacidade da terra, a comida do bloco primeiro, o resto pelo mundo (fruit_plantation) |
| sugar | -3 | +0 | -1 | +0 | -1 | -0 | -0 | -0 | -1 | -2 | fazenda: capacidade da terra, a comida do bloco primeiro, o resto pelo mundo (sugarcane_plantation, sugar_beet_farm) |
| coffee | -2 | +0 | +0 | +0 | -0 | -2 | -2 | -1 | -2 | +0 | fazenda: capacidade da terra, a comida do bloco primeiro, o resto pelo mundo (coffee_plantation) |
| tea | +0 | +0 | -6 | +0 | -6 | -11 | +0 | +0 | -0 | +0 | fazenda: capacidade da terra, a comida do bloco primeiro, o resto pelo mundo (tea_plantation) |
| cocoa | -1 | -1 | +0 | -1 | +0 | -2 | -2 | -1 | -2 | -1 | fazenda: capacidade da terra, a comida do bloco primeiro, o resto pelo mundo (cocoa_plantation) |
| tobacco | -27 | +0 | -15 | +0 | -18 | -5 | -1 | -0 | -12 | -0 | fazenda: capacidade da terra, a comida do bloco primeiro, o resto pelo mundo (tobacco_plantation) |
| beverages | -2 | +0 | -1 | -2 | +0 | +0 | +0 | -1 | +0 | -43 | fazenda: capacidade da terra, a comida do bloco primeiro, o resto pelo mundo (vineyard) |
| processed_food | -20 | -20 | -21 | -4 | -30 | -7 | -20 | -10 | -19 | -13 | `food_industry`: do tamanho da demanda do bloco |
| cotton | +0 | +0 | -2 | +0 | -2 | -6 | +0 | +0 | +0 | -1 | fazenda: capacidade da terra, a comida do bloco primeiro, o resto pelo mundo (cotton_plantation) |
| wool | +100 | +125 | +107 | +0 | +115 | +0 | +154 | +0 | +0 | +0 | fazenda: capacidade da terra, a comida do bloco primeiro, o resto pelo mundo (livestock_ranch); também produto conjunto |
| natural_rubber | +0 | +0 | +2 | +14 | +3 | +0 | +0 | +0 | +0 | +7 | fazenda: capacidade da terra, a comida do bloco primeiro, o resto pelo mundo (rubber_plantation) |
| plant_fibers | -16 | +0 | -0 | +0 | -19 | -11 | +0 | -3 | +0 | -6 | fazenda: capacidade da terra, a comida do bloco primeiro, o resto pelo mundo (fiber_plantation) |
| timber | +0 | +1 | -1 | +0 | -0 | -1 | +0 | +1 | -1 | +0 | fazenda: capacidade da terra, a comida do bloco primeiro, o resto pelo mundo (forestry) |
| iron_ore | +14 | +0 | +0 | +3 | +23 | +0 | +18 | +0 | +0 | +0 | mina: jazida, partes do mundo pelo peso de 1925 (iron_mine) |
| copper_ore | +0 | -0 | -2 | -1 | -2 | -2 | -0 | -0 | -2 | -2 | mina: jazida, partes do mundo pelo peso de 1925 (copper_mine) |
| bauxite | +0 | +0 | +2 | +15 | +0 | +0 | +0 | +0 | +6 | +3 | mina: jazida, partes do mundo pelo peso de 1925 (bauxite_mine) |
| gold | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | mina: jazida, partes do mundo pelo peso de 1925 (gold_mine) |
| lead_zinc_ore | +15 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | mina: jazida, partes do mundo pelo peso de 1925 (lead_zinc_mine) |
| tin_ore | +0 | +4 | +5 | +0 | +0 | +0 | +0 | +0 | +0 | +6 | mina: jazida, partes do mundo pelo peso de 1925 (tin_mine) |
| nickel_ore | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | mina: jazida, partes do mundo pelo peso de 1925 (nickel_mine) |
| manganese_ore | +0 | +0 | +0 | +27 | +0 | +0 | +0 | +0 | +0 | +0 | mina: jazida, partes do mundo pelo peso de 1925 (manganese_mine) |
| chromite | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | mina: jazida, partes do mundo pelo peso de 1925 (chromium_mine) |
| tungsten_ore | -5 | +0 | -5 | +0 | -9 | -8 | -9 | -0 | -7 | -8 | mina: jazida, partes do mundo pelo peso de 1925 (tungsten_mine) |
| sulfur | +34 | +0 | +0 | +0 | +0 | +0 | +0 | +4 | +19 | +0 | mina: jazida, partes do mundo pelo peso de 1925 (sulfur_mine) |
| potash | +0 | +0 | +0 | +0 | +2 | +14 | +0 | +0 | +0 | +0 | mina: jazida, partes do mundo pelo peso de 1925 (potash_mine) |
| coal | -0 | -6 | -0 | -9 | -11 | -0 | -2 | -7 | -17 | -6 | mina: jazida, partes do mundo pelo peso de 1925 (coal_mine) |
| crude_oil | +312 | +0 | +4 | +0 | +0 | +0 | +218 | +0 | +0 | +125 | mina: jazida, partes do mundo pelo peso de 1925 (oil_well) |
| natural_gas | +0 | -34 | -35 | -43 | -43 | -37 | -6 | -42 | -44 | -22 | mina: jazida, partes do mundo pelo peso de 1925 (oil_well, gas_field); também produto conjunto |
| fuel | -15 | -1 | -20 | -5 | -18 | -6 | -4 | -7 | -7 | -2 | `oil_refinery`: do tamanho da demanda do bloco |
| electricity | +17 | +28 | +107 | +43 | +89 | +13 | +583 | +44 | +42 | +146 | bem local: por estado, a leitura do mercado não vale |
| steel | +5 | +0 | +0 | +0 | +0 | +3 | +0 | +4 | +2 | +0 | `steel_mill`: do tamanho da demanda do bloco |
| aluminium | +0 | +0 | +0 | +0 | +0 | -0 | +0 | +0 | -1 | +0 | `aluminium_smelter`: do tamanho da demanda do bloco |
| copper | +0 | +0 | -4 | +0 | -2 | +0 | +0 | +0 | +0 | -2 | `copper_smelter`: do tamanho da demanda do bloco |
| base_metals | -26 | +0 | -13 | +0 | -4 | +0 | -8 | +0 | -42 | -47 | `base_metal_smelter`: do tamanho da demanda do bloco |
| ferroalloys | -18 | -0 | -12 | -1 | +0 | -9 | +0 | -1 | -13 | +0 | `ferroalloy_plant`: do tamanho da demanda do bloco |
| chemicals | +7 | +6 | +0 | +6 | +0 | +15 | +9 | +11 | +14 | +8 | `chemical_plant`: do tamanho da demanda do bloco; mais o conjunto de oil_refinery |
| fertilizer | +21 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | `fertilizer_plant`: do tamanho da demanda do bloco |
| explosives | -3 | -1 | -2 | +0 | +0 | +0 | -6 | +0 | -15 | +0 | `explosives_plant`: do tamanho da demanda do bloco |
| cement | -12 | +0 | -13 | +0 | +0 | -1 | +0 | -1 | -12 | +0 | `cement_plant`: do tamanho da demanda do bloco |
| glass | -1 | -0 | -2 | -0 | +0 | +0 | -0 | +0 | -5 | +0 | `glassworks`: do tamanho da demanda do bloco |
| paper | -43 | -32 | -33 | -43 | -29 | -38 | -16 | -21 | -31 | -35 | `paper_mill`: do tamanho da demanda do bloco |
| textiles | +24 | +2 | +0 | +0 | +9 | +23 | +0 | +12 | +11 | +6 | `textile_mill`: do tamanho da demanda do bloco |
| plastics | -3 | -2 | -11 | +0 | +0 | +0 | -6 | +0 | -19 | +0 | `plastics_plant`: do tamanho da demanda do bloco |
| clothes | -1 | -6 | -2 | -1 | -8 | -1 | -6 | -2 | -4 | -4 | `garment_factory`: do tamanho da demanda do bloco |
| furniture | +0 | -1 | -3 | -0 | -1 | +0 | -3 | +0 | -2 | -3 | `furniture_workshop`: do tamanho da demanda do bloco |
| household_goods | +4 | +0 | +0 | +2 | +2 | +2 | +0 | +2 | +2 | +0 | `household_goods_factory`: do tamanho da demanda do bloco |
| consumer_electronics | -2 | -5 | -6 | -6 | -5 | -3 | -7 | -3 | -7 | -8 | `electronics_plant`: do tamanho da demanda do bloco |
| appliances | -4 | -4 | -8 | -4 | -6 | -3 | -6 | -2 | -8 | -8 | `appliance_factory`: do tamanho da demanda do bloco |
| automobiles | -1 | -4 | -5 | -10 | -4 | -0 | -2 | -0 | -0 | -5 | `automobile_plant`: do tamanho da demanda do bloco |
| medicines | -44 | -16 | -28 | -25 | -23 | -34 | -12 | -15 | -23 | -25 | `pharmaceutical_plant`: do tamanho da demanda do bloco |
| luxury_goods | +0 | -6 | -4 | -11 | -2 | -0 | -5 | -1 | -1 | -5 | `luxury_workshop`: do tamanho da demanda do bloco |
| tools | -0 | +0 | -2 | -0 | -0 | +0 | +0 | +1 | +1 | -5 | `tool_works`: do tamanho da demanda do bloco |
| machinery | -0 | +0 | -2 | -0 | -0 | +0 | +0 | +0 | -1 | -2 | `machinery_plant`: do tamanho da demanda do bloco |
| engines | +33 | +0 | +4 | +1 | +24 | +28 | +0 | +29 | +11 | +38 | `engine_works`: do tamanho da demanda do bloco |
| electrical_equipment | +0 | -0 | -3 | -1 | -2 | +2 | +0 | +0 | +1 | -7 | `electrical_works`: do tamanho da demanda do bloco |
| rolling_stock | +3 | -0 | -4 | -1 | +2 | +2 | +0 | +2 | +3 | -7 | `rolling_stock_works`: do tamanho da demanda do bloco |
| small_arms | +809 | +9 | -11 | +20 | -16 | +175 | -66 | -42 | -1 | -25 | `small_arms_factory`: do tamanho da cesta do Estado da semente; a demanda da semana 1 é das forças (conta minha) |
| ammunition | +513 | -50 | -25 | +1 | -38 | +133 | -73 | -52 | -26 | -34 | `munitions_plant`: do tamanho da cesta do Estado da semente; a demanda da semana 1 é das forças (conta minha) |
| artillery | +770 | +9 | -21 | +21 | -24 | +165 | -65 | -44 | -1 | -20 | `artillery_foundry`: do tamanho da cesta do Estado da semente; a demanda da semana 1 é das forças (conta minha) |
| armored_vehicles | -100 | -100 | -100 | -100 | -100 | -100 | -100 | -100 | -100 | -100 | `armor_plant`: a semente não vê demanda (fora da cesta do Estado de 1925); a da semana 1 é das forças (conta minha) |
| warships | +713 | +10 | -17 | +21 | -21 | +167 | -66 | -43 | -5 | -20 | `naval_yard`: do tamanho da cesta do Estado da semente; a demanda da semana 1 é das forças (conta minha) |
| military_aircraft | +710 | +9 | -28 | +20 | -25 | +172 | -65 | -46 | -7 | -14 | `military_aircraft_plant`: do tamanho da cesta do Estado da semente; a demanda da semana 1 é das forças (conta minha) |
| transportation | -5 | -7 | -5 | -10 | -4 | -7 | -4 | -4 | -7 | -5 | bem local: por estado, a leitura do mercado não vale |
| services | -8 | -9 | -8 | -14 | -7 | -10 | -10 | -7 | -10 | -8 | `trade_center`: do tamanho da demanda do bloco |
| finance | -0 | -9 | -4 | -15 | -4 | -3 | -9 | -4 | -5 | -7 | `bank`: do tamanho da demanda do bloco |
| telecommunications | +0 | -6 | -5 | -7 | -3 | -3 | -8 | -3 | -6 | -5 | `telecom_exchange`: do tamanho da demanda do bloco |
| construction | -1 | +0 | -2 | -0 | -1 | -0 | +0 | -0 | -1 | -1 | `construction_sector`: do tamanho da demanda do bloco |
| schooling | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | `school`: do tamanho da demanda do bloco |
| housing | +2 | +0 | +2 | +2 | -1 | +1 | +1 | +1 | -1 | +1 | `urban_housing`: do tamanho da demanda do bloco |
| hospital_care | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | `hospital` (público): o Estado compra tudo |
| research | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | +0 | `laboratory`: do tamanho da demanda do bloco |
| phosphate_rock | +0 | – | – | – | +117 | – | – | – | – | – | mina: jazida, partes do mundo pelo peso de 1925 (phosphate_mine) |

O que a tabela mostra (medido):
- **O corte por mão de obra não pesa.** `k_other` é 1,00 em todos os blocos dos 10 mercados. No
  mundo, o menor é 0,87 (Tuvalu).
- **O que a semente planeja chega à primeira semana.** Nos bens de fábrica, a oferta da semana 1
  fica de 0 % a 2 % abaixo da oferta planejada. Exemplo: serviços dos EUA, 7.220.415 planejados
  contra 7.162.100 por semana.
- **As sobras grandes têm três origens:**
  - produto conjunto e terra: leite, carne e lã;
  - minas pelo peso de 1925: petróleo dos EUA (+312 %) e da URSS (+218 %);
  - armas: a semente dimensiona pela cesta do Estado.
- **As faltas largas são os bens da cesta do Estado:** papel (−16 % a −43 %), remédios (−12 % a
  −44 %), serviços (−7 % a −14 %) e transporte. Nos EUA, a falta de papel é 167.100 por semana e
  a compra do Estado é 160.520. A de remédios é 201.260, contra 207.630 do Estado.
- **Também faltam:** o gás natural (−22 % a −44 % em oito dos dez; produto conjunto do poço de
  petróleo) e a comida processada (−4 % a −30 %).
- **Os blindados (−100 %):** a semente não vê demanda deles, porque estão fora da cesta do Estado
  de 1925.
- **Conta minha:** nas armas, a demanda da semana 1 vem das forças (`forces_1925_standard`), não
  da cesta. Por isso os EUA e a Alemanha sobram, e a URSS e o Japão faltam.

### 2. Por que serviços e finanças faltam

#### Na largada: a demanda da semana 1 passa a estimativa da semente (medido)

Em cada bloco, a semente faz a oferta de serviços igual à demanda que ela estima, a menos de
0,2 %. Na semana 1, a demanda de serviços já é de 7 % a 16 % maior. A conta da semente separa a
demanda de serviços em famílias (com o público e a manutenção) e Estado. A semana 1 dá a compra do
Estado (`goods_budget` pela cesta) e os insumos das fábricas; as famílias são o resto:

| país | famílias, semente | famílias, semana 1 | Estado, semente | Estado, semana 1 | falta na semana 1 |
|---|---|---|---|---|---|
| EUA | 6.768.746 | 7.064.130 (+4,4 %) | 436.873 | 702.740 (+61 %) | −7,9 % |
| China | 1.635.783 | 1.701.524 (+4,0 %) | 57.689 | 160.020 (+177 %) | −9,0 % |
| Reino Unido | 2.203.752 | 2.333.241 (+5,9 %) | 125.709 | 175.640 (+40 %) | −8,3 % |
| Índia | 1.312.618 | 1.439.176 (+9,6 %) | 57.754 | 147.320 (+155 %) | −13,6 % |
| França | 1.710.159 | 1.785.612 (+4,4 %) | 91.981 | 139.490 (+52 %) | −6,8 % |
| Alemanha | 1.776.543 | 1.945.140 (+9,5 %) | 101.694 | 128.470 (+26 %) | −9,5 % |
| URSS | 1.083.254 | 1.154.940 (+6,6 %) | 29.514 | 77.153 (+161 %) | −9,7 % |
| Japão | 1.064.810 | 1.087.926 (+2,2 %) | 52.436 | 107.460 (+105 %) | −6,6 % |
| Itália | 889.614 | 958.575 (+7,8 %) | 52.172 | 83.303 (+60 %) | −9,8 % |
| Países Baixos | 640.443 | 674.830 (+5,4 %) | 36.690 | 63.201 (+72 %) | −8,5 % |

Unidades de serviço por semana. Os insumos das fábricas são de 0,2 % da demanda e ficam fora da
tabela.
- **Medido:** nos EUA, a demanda passa a semente em 560 mil por semana; metade vem do Estado e
  metade das famílias.
- **Finanças:** nenhuma compra do Estado nem insumo; a falta da semana 1 (de −0,2 % nos EUA a
  −15,5 % na Índia) é toda das famílias.
- **Conta minha:** o orçamento de bens do Estado na semana 1 (`public::goods_budget`: receita mais
  folga de déficit, menos folha e obras) é maior que o da semente (`spending`: a folha × fator ou
  os impostos menos a folha). As duas contas não são a mesma.

#### A divisão do orçamento do Estado (`seed_state_split`, medido)

O `seed_state_budget` iguala o tamanho do orçamento de bens da semente ao da semana 1. No perfil
cheio, a divisão continua diferente:
- **A semana 1** compra primeiro o militar. Em `ai_budget`, a IA fixa a fatia militar no dia 3 de
  janeiro: o piso de manutenção das forças de 1925, mais a parte da ameaça. As forças pegam desse
  dinheiro a comida, a roupa, o combustível e os remédios que consomem, e o resto vai às armas na
  proporção da cesta militar (`war::system`). Os bens civis ficam com o resto do orçamento, pelos
  pesos da cesta (`public::fixed_basket`).
- **A semente** dava os pesos fixos da cesta a todos os bens. Quando a IA fixa uma fatia militar
  menor que o peso militar da cesta, a parte civil cresce; papel e remédios faltavam mesmo com o
  orçamento igualado.

Com a chave, a semente roda duas vezes. O primeiro mundo dá as forças de 1925 e o plano da IA; a
semente é refeita com a divisão da semana 1: o consumo das forças primeiro, o resto da fatia
militar nas armas da cesta, os bens civis com o resto. Isso custa uma segunda semente: um ano de
jogo levou 10,0 s com `ssb` e 10,4 s com as duas chaves (medido, uma amostra). Sem a chave a conta
é a de antes, e a hash padrão de 10 anos não muda.

Oferta menos demanda, sobre a demanda, na semana 1 do perfil cheio (por cento; medido):

| país | papel: nada | `ssb` | `ssb`+`sst` | remédios: nada | `ssb` | `ssb`+`sst` | serviços: nada | `ssb` | `ssb`+`sst` |
|---|---|---|---|---|---|---|---|---|---|
| EUA | −42,9 | −29,0 | −3,2 | −43,9 | −28,6 | −0,4 | −7,9 | −5,4 | −0,1 |
| China | −32,5 | −6,6 | −0,5 | −16,3 | −3,1 | +0,2 | −9,0 | −5,8 | −4,9 |
| Reino Unido | −32,7 | −13,7 | −4,4 | −28,1 | −10,7 | −1,6 | −8,3 | −5,6 | −4,1 |
| Índia | −43,1 | −18,8 | −1,1 | −24,9 | −9,9 | +0,8 | −13,6 | −9,9 | −7,2 |
| França | −28,8 | −8,7 | −3,8 | −23,1 | −5,8 | −0,4 | −6,8 | −4,0 | −3,1 |
| Alemanha | −38,2 | −22,4 | −0,9 | −34,2 | −19,6 | +0,2 | −9,5 | −7,1 | −2,9 |
| URSS | −16,4 | +16,0 | −0,6 | −12,4 | +11,5 | −0,6 | −9,7 | −6,5 | −8,1 |
| Japão | −21,1 | +2,4 | −0,8 | −14,7 | +3,3 | +0,8 | −6,6 | −3,6 | −4,1 |
| Itália | −30,9 | −11,6 | −3,4 | −22,5 | −7,5 | −0,5 | −9,8 | −7,2 | −5,8 |
| Países Baixos | −34,7 | −15,1 | −5,5 | −24,8 | −9,2 | +0,0 | −8,5 | −5,9 | −4,7 |

`ssb` é `seed_state_budget`; `sst` é `seed_state_split`.
- **Só a divisão** (`sst` sem `ssb`) deixa papel e remédios de −15 % a −35 %. O orçamento da
  semente continua pequeno, e as armas faltam de 35 % a 57 %.
- **Só o orçamento** sobra armas: nos EUA, oferta de armas leves 13 vezes a demanda, de munição
  9 vezes. A semente as fez pelo peso militar da cesta, e a semana 1 compra comida e roupa das
  forças antes.
- **As duas juntas** fecham papel e remédios a menos de 6 % e armas a menos de 19 %. A comida
  processada das forças, que faltava 20 % nos EUA, falta 4 %.
- **O que sobra nos serviços** (de 0 a 8 %) vem das famílias, como mostra a tabela anterior.

Rodada de 101 anos no perfil cheio, `ssb` contra `ssb`+`sst` (medido, uma amostra de cada):
- **Utilização em julho, 1925–32:** nos EUA, de 0,945–0,827 para 0,963–0,831; no Reino Unido e na
  Alemanha, até 1,1 ponto mais alta nos primeiros anos e igual depois de 1930.
- **PIB da metrópole, 1929→33:** EUA +15,4 % → +13,9 %; Reino Unido +15,8 % → +16,3 %; Alemanha
  +11,2 % → +11,5 %. O PIB de 1929 sobe de 1 % a 2 %.
- **Placar de 2025:** PIB mundial de 95,7 para 93,6 trilhões, contra 133,4 da referência. O erro do
  PIB per capita (as três medidas) vai de 0,52 / 0,94 / 0,74 para 0,52 / 0,89 / 0,69, e a
  correlação de postos de 0,59 para 0,62.
- **CPU:** a do usuário não se compara; outra compilação rodou junto com uma das duas.

#### Depois: o fundo está prometido e o banco não dá lucro (medido, com a réplica)

Portas do investimento nos EUA, no dia 2 de cada janeiro (`monthly::Investment`):
- **hurdle:** retorno mínimo;
- **prometido:** o fundo já comprometido com bens de obra e fila, pelos preços do dia (a regra
  do jogo, `construction_loop_fix` desligada), sobre o fundo;
- **retorno:** o melhor retorno anual de um nível novo do tipo entre os estados;
- **estados com mãos:** estados com gente parada que chega para um nível.

| ano | hurdle | prometido / fundo | comércio (`trade_center`) | banco (`bank`) | construção | ferramentas | estados com mãos |
|---|---|---|---|---|---|---|---|
| 1925 | 0,065 | 0,00 | 0,32 | −0,02 | 0,51 | 0,45 | 60 de 63 |
| 1926 | 0,049 | 1,00 | 0,38 | −0,08 | 1,02 | 0,46 | 57 |
| 1927 | 0,048 | 1,00 | 0,40 | −0,06 | 0,90 | 0,43 | 54 |
| 1928 | 0,047 | 1,00 | 0,42 | −0,04 | 0,79 | 0,39 | 51 |
| 1929 | 0,046 | 1,00 | 0,44 | −0,02 | 0,66 | 0,39 | 45 |
| 1930 | 0,045 | 1,01 | 0,44 | 0,01 | 0,54 | 0,38 | 39 |
| 1931 | 0,045 | 1,00 | 0,46 | 0,03 | 0,49 | 0,47 | 30 |
| 1932 | 0,044 | 1,01 | 0,48 | 0,06 | 0,47 | 0,43 | 23 |

- **O hurdle não trava os serviços.** O comércio rende de 0,32 a 0,48, de 5 a 10 vezes o hurdle,
  em 50 a 51 dos 63 estados. Ele está sempre em utilização 1,00, ocupado para a regra.
- **O banco não passa no hurdle.**
  - Nos EUA, o retorno é negativo até 1929 e fica abaixo do hurdle até 1931.
  - Na Alemanha, é negativo de 1925 a 1932.
  - No Reino Unido, passa em 21 de 109 estados.
  - O nível do banco faz 3.000 de finanças com 970 empregos. O do comércio faz 6.000 de serviços
    com 960 (valores de desenho de `buildings.ron`).
  - **Conta minha:** pelos preços de base, o banco agrega metade do valor por emprego do
    comércio. Pelo salário médio do mercado, ele dá prejuízo. As finanças só crescem quando o
    preço delas sobe com a falta.
- **O fundo está prometido.** De 1926 a 1932, em todo janeiro, o já prometido é 100 % do fundo.
  Em julho, ele fica entre 46 % e 99 %. Com o fundo prometido, o orçamento do mês é zero e nada
  novo começa. O fundo cheio, 2,2 × 10¹¹ em 1925, já está gasto em obra que espera.
- **O que o fundo escolhe:** o maior retorno primeiro, e a construção rende mais que o comércio.
  A fila dos EUA (de 1.400 a 2.100 obras) é puxada pelo setor de construção:

  | data | primeiros da fila dos EUA (obras) |
  |---|---|
  | 1925-07 | construção 212, máquinas 188, centrais elétricas 119, telefonia 103, milho 99 |
  | 1927-07 | construção 473, telefonia 175, artigos de luxo 160, comércio 116, ferramentas 93 |
  | 1929-07 | construção 217, comércio 209, telefonia 144, luxo 138, habitação 108 |
  | 1931-07 | habitação 114, telefonia 110, comércio 109, portos 99, material ferroviário 87, banco 86 |

  No Reino Unido, a construção é de 23 % a 30 % da fila em 1927, 1931 e 1932. Em julho de 1929
  ela não está entre as primeiras, com o setor sem método. Na Alemanha, o comércio lidera de julho
  de 1931 em diante.
- **Mãos:** os estados dos EUA com gente parada que chega para um nível caem de 60 para 23 de 1925
  a janeiro de 1932, e voltam a 44 em julho de 1932.
- **Conta minha:** a mão de obra ainda não trava o comércio, que tem mãos em 23 a 60 estados. Mas
  a folga cai. O desemprego alto de 1930–32 mede todas as profissões, e a regra conta
  só camponeses, operários e informais (está na fila de calibração).

#### O gargalo de ferramentas da construção dos EUA em 1931–32 (medido)

- **O que se encomenda:** os bens de obra ainda por comprar (`Market::construction`, valor pelos
  preços do dia) seguem um ciclo todo ano:
  - de dezembro para janeiro, eles sobem de 1,4 a 3,8 vezes: 6,0 × 10⁹ para 1,7 × 10¹⁰ em 1928;
    8,3 × 10⁹ para 3,0 × 10¹⁰ em 1930;
  - de dezembro de 1931 para janeiro de 1932, eles sobem 20 vezes: 5,5 × 10⁹ para 1,13 × 10¹¹;
  - em fevereiro de 1932 chegam a 3,36 × 10¹¹.
- **Quem encomenda:** só dois lugares do código somam a esse estoque.
  - As obras novas de cada mês (`monthly.rs`). Elas não explicam o salto: a fila cai de 1.299
    para 1.265 obras.
  - As trocas de método de janeiro (`yearly::paid_switches`), pagas com o que sobra do fundo
    além do prometido.
  - **Conta minha:** o salto de janeiro de 1932 é a troca de método. Em 1931 a fila esvaziou (o
    prometido caiu para 49 % em julho) e o fundo subiu de 9,8 × 10¹⁰ para 1,48 × 10¹¹. Sobrou
    fundo livre na virada do ano, e ele foi todo para equipamento numa semana.
- **As ferramentas faltam:** até janeiro de 1932, as ferramentas não estão entre as seis maiores
  faltas dos EUA. Em fevereiro, a compra delas cai para 0,08 e fica de 0,08 a 0,11 até agosto. O
  material ferroviário cai para 0,10.
- **A trava:** em julho de 1932, o setor de construção e a fábrica de ferramentas não têm método
  que possa rodar em nenhum dos 63 estados.
  - `method_usable` recusa o método se a compra de algum insumo está abaixo de 0,5.
  - Os dois tipos usam ferramentas como insumo: a construção usa 80 por nível no método manual e
    50 no mecanizado; a fábrica de ferramentas usa 4 a 6.
  - Sem ferramentas, ninguém pode construir a fábrica que faz ferramentas. A falta só acaba
    quando as encomendas se gastam, a um oitavo por semana.
- **Na Alemanha e no Reino Unido:** o setor de construção também fica sem método em todos os
  estados, sem o salto de 1932: na Alemanha, nas leituras de julho de 1927 a 1931; no Reino Unido,
  de fevereiro a maio de 1925, de outubro de 1928 a fevereiro de 1930 e de agosto de 1930 a
  fevereiro de 1931. Não separei qual insumo fica abaixo de 0,5.

### 3. A NLD1: a colônia somada à metrópole (medido)

Os serviços se vendem no mercado inteiro: a metrópole e as colônias são uma oferta e uma demanda.
- **Na semente, a soma não cria falta.** Cada bloco recebe a oferta da sua própria demanda. Nos
  Países Baixos, as colônias têm 52 % da demanda de serviços: 353.483 por semana planejados contra
  353.483 de demanda. A metrópole tem 325.314 contra 325.314.
- **Na semana 1, a falta não segue o peso das colônias:**

  | país | parte das colônias na demanda de serviços | falta na semana 1 |
  |---|---|---|
  | Países Baixos | 52,1 % | −8,5 % |
  | França | 17,1 % | −6,8 % |
  | Japão | 14,6 % | −6,6 % |
  | Reino Unido | 12,5 % | −8,3 % |
  | EUA | 1,6 % | −7,9 % |
  | Alemanha, URSS, China, Índia | 0 % | −9,0 % a −13,6 % |

- **De 1925 a 1932, também não.** A compra de serviços em julho dos Países Baixos (0,82 → 0,73)
  anda com a da URSS (0,82 → 0,74) e da França (0,85 → 0,71). As finanças dos Países Baixos
  (0,81 → 0,62) andam com as dos EUA (0,83 → 0,60).
- **Resposta (medido nos 10 mercados): nada da falta de serviços vem de somar a colônia à
  metrópole.** A falta é do Estado e das famílias na largada, e do investimento depois.
- **Conta minha:** o que a NLD1 decide é onde fica o comércio que atende o mercado, não quanto
  falta. Como o mercado é um só, um nível novo na metrópole atende a demanda da colônia.

### O que isto diz para a calibração (conta minha)

- **A semente e o primeiro mês contam o Estado de dois jeitos.** O orçamento de bens do Estado na
  semana 1 é de 26 % a 177 % maior que o da semente. Isso basta para a falta de papel, remédios e
  metade da de serviços. Igualar as duas contas é conserto de semente, atrás de chave, com a hash
  neutra.
- **O banco não se paga pelo salário do mercado.** Ou o preço das finanças, ou o valor do nível,
  ou os empregos dele estão fora. É dado de `buildings.ron`, para a calibração, com fonte.
- **O fundo prometido trava a obra nova o tempo todo.** A construção rende mais e vai na frente.
  Sem construção, a fila não anda. O comércio com retorno de 0,4 espera.
- **A troca de método de janeiro gasta o fundo livre de uma vez.** Os dois tipos que fariam
  ferramentas e obra ficam sem método enquanto faltam ferramentas. São duas regras para olhar:
  - espalhar a troca de método pelo ano;
  - deixar o método de quem faz o próprio insumo rodar com a compra baixa.
  As duas mudam o jogo e vão como proposta, não neste estudo.

## O contágio que prende em −1000 (estudo, 2026-12-04)

Pergunta do orquestrador: por que a confiança dos investidores dos EUA fica em −1000 desde 1960
nas duas rodadas do estudo 3 (65 chaves + I1, com e sem a guerra, 1925–1968).

### Medido (sonda de 11 países, 1925–1960)

- Os 11 maiores mercados chegam a −1000 entre 1927 e 1930 e ficam lá até 1960. Não é só nos EUA,
  e não começa em 1960.
- Japão, União Soviética e China têm a mesma trajetória, sem perda própria: 38 → −142 → −430 →
  −766 → −1000. Só a narrativa (a média do mundo) os empurra, de −9 a −50 por mês.
- Com o mundo em −1000, o contágio do mês fica parado: EUA −199, Reino Unido −384, Alemanha −348,
  França −133, os outros −49 ou −50.

### O mecanismo (código)

`econ::confidence::step` soma ao investidor, todo mês, o **nível** dos outros:

- dos credores, `parcela × min(confiança, 0)`, com peso `contagion_debt` (300 ‰);
- dos devedores, o mesmo pela metade;
- da média do mundo ponderada pelo PIB, com o próprio país dentro, `min(média, 0) × 50 ‰`.

Com a média em −1000, só a narrativa tira 50 por mês; a calmaria devolve 1000/60 ≈ 17 por mês.
Sozinho, nenhum país sai: −1000 é um ponto fixo que absorve. Não é contador preso, nem sinal
trocado, nem piso: o piso só segura o que o contágio empurra para baixo. É erro de regra: o texto
acima diz que a confiança dos outros **puxa**, e a crise que vacina e é esquecida em uma geração
(Akerlof e Shiller) não cabe num pânico que nunca acaba.

### A correção, atrás da chave `contagion_pull`

O contágio puxa cada mercado para o nível mais baixo dos credores, dos devedores e da média,
pelos mesmos pesos: `peso × min(outro − próprio, 0)`. Um credor em pânico ainda derruba o
devedor confiante, na mesma ordem (o teste `the_pull_infects_in_the_right_order`). Mas quem está no
mesmo nível que o mundo só é puxado pelo que subiu à frente dos outros, e a calmaria traz todos
de volta (o teste `a_world_in_panic_recovers_only_with_the_pull`: três países ligados por dívida,
todos em −1000 e sem perda, ficam em −1000 com a regra antiga e voltam a −280 em cinco anos e a
zero em dez com a nova; conta minha, numa réplica da regra). Desligada, a regra antiga segue, com a hash de
sempre. Os pesos não mudam: o ajuste deles é da calibração.

### Medido: 101 anos com a chave (65 chaves + I1 + `contagion_pull`, contra 65 + I1)

- A confiança sai do fundo. Nos EUA ela anda com as perdas do próprio país: −844 em 1927 e
  +48 em 1935; −1000 em 1957, −466 em 1963 e de novo −1000 de 1965 a 1973. O contágio desses
  anos é zero ou quase.
- O PIB dos EUA cai: −2 % em 1965, −41 % em 1990, −31 % em 2025. A trilha é 4,5 tri em 1964 e
  4,4 tri em 1972, contra 6,1 tri na base. As três confianças ficam em −1000 de 1969 a 1973.
  É o mecanismo do estudo 3 (o `walk` sem zona morta, e o lucro
  1,5–5,6 % abaixo da tendência que vira pânico do banco e da família). Antes, ele ficava
  escondido porque o investidor já estava preso em −1000 e uma perda nova não mudava nada.
- Nos outros países o efeito é pequeno: Reino Unido 0 %, França −2 % e Japão −4 % em 2025;
  China +20 %, União Soviética +11 %, Brasil +6 %. Mundo em 2025: 94,5 tri contra 95,6.
- Placar de 2025: 0,52 / 1,01 / 0,76, posto 0,60, contra 0,52 / 0,90 / 0,69, posto 0,64.

A chave conserta a armadilha, mas deixa à mostra o amplificador sem zona morta. O ajuste dele
(zona morta, peso da perda, `run_at`) é número para a calibração, não para esta chave. Ligar a
`contagion_pull` no perfil cheio antes disso derruba os EUA.

## A faixa morta (chave `confidence_deadband`, 2026-12-04)

Pedido do orquestrador: a fragilidade dos EUA contamina toda medida. O estudo 3 e a RD1
(`rules-together.pt-BR.md`) mostraram que uma perturbação pequena derruba os EUA dos anos 1960 em
20 % a 26 %. A suspeita era o `walk`, que não tem faixa morta.

### A regra

Com a chave `confidence_deadband`, a perda de um mês até `deadband` (50 ‰ em
`data/economy/confidence.ron`) é ruído do ciclo. Ela não tira confiança, e a calmaria continua.
Acima da faixa, só o excesso conta, então a queda começa pequena na borda da faixa. A regra vale
para as três confianças. 50 ‰ é **valor de desenho**, não mira ano nenhum: equivale a lucro até
5 % abaixo da tendência de dois anos, ou a desemprego até 1,25 ponto acima da própria tendência.
Desligada, toda perda conta inteira, e a hash padrão não muda (`71d55cda…`).

### Medido: a faixa não estabiliza os EUA, porque a fragilidade não é da confiança

Rodadas de 101 anos no cheio + I1, `main` `bc442159`, data hash `c6c16c40b96608af`, uma amostra
de cada.

| PIB dos EUA, perturbação contra a sua base | 1975 | 1990 | 2025 |
|---|---|---|---|
| `seed_state_split`, sem a faixa | −25 % | −58 % | −26 % |
| fase 7 (H2, H3, `claim_held`), sem a faixa | −25 % | −56 % | −21 % |
| `seed_state_split`, com a faixa | −22 % | −47 % | −31 % |
| fase 7, com a faixa | −21 % | −47 % | −36 % |
| `seed_state_split`, com a faixa e a `contagion_pull` | −22 % | −47 % | −40 % |
| `seed_state_split` + `construction_loop_fix` | +18 % | +1 % | +1 % |
| fase 7 + `construction_loop_fix` | +2 % | +1 % | +0 % |
| `seed_state_split` + `construction_loop_fix`, com a faixa | −1 % | +0 % | −2 % |
| fase 7 + `construction_loop_fix`, com a faixa | +10 % | +1 % | −0 % |

O que a sonda dos EUA mostrou de 1962 a 1975, com a faixa, sem e com `seed_state_split`:
- **A confiança é a mesma nas duas rodadas.** Os investidores ficam em −1000 o tempo todo (o
  contágio que prende, sem a `contagion_pull`). Bancos e famílias sobem devagar, de 728 a 779. A
  confiança não separa as duas.
- **O que separa é a trava da construção.** Na rodada perturbada falta explosivo: atendimento de
  0,00 e 63 % da falta. Nenhuma obra termina, e o dinheiro já prometido fica preso. Ficam
  comprometidos 5,1e11 contra 1,9e12 pedidos em 1964, e 3,9e11 contra 1,6e12 em 1972. A fila cai
  para 23–46 obras, contra centenas na base.
- **Por isso os níveis param e o fundo enche.** São 81,3 mil níveis em 1964 e 81,6 mil em 1968; o
  fundo fica em 18 % do PIB.
- **A base escapa por acaso.** Lá o explosivo não falta, e a fila anda (544 a 1.509 obras).

A trava é a que a chave `construction_loop_fix` já corrige. Com ela, o dinheiro prometido à obra
é contado a preço-base, e a fábrica do bem em falta pode ser ampliada mesmo assim. Ela está fora
do perfil cheio. Com ela, as duas perturbações deixam de derrubar os EUA: de −2 % a +1 % em 1990 e
em 2025. O critério da estabilidade é cumprido sem a faixa. O +18 % de 1975 é passageiro.

O PIB mundial de 2025, nas mesmas rodadas:

| Rodada | Mundo 2025 (tri) |
|---|---|
| Cheio + I1 | 95,6 |
| + faixa | 91,7 |
| + faixa + `contagion_pull` | 96,0 |
| + `construction_loop_fix` | 101,3 |
| + `construction_loop_fix` + faixa | 97,9 |

O placar de 2025, posto: 0,64 / 0,59 / 0,56 / 0,59 / 0,63.

### O que isto diz (conta minha)

- **A fragilidade dos EUA é da construção, não da confiança.** A proposta para a RD1 é pôr
  `construction_loop_fix` no perfil cheio. Assim, uma comparação dos EUA entre duas rodadas volta
  a medir a regra.
- **A faixa morta fica como regra à parte, desligada.** Ela faz o que promete: a perda pequena não
  tira confiança. Mas não é a solução da fragilidade. O valor fica para a calibração.
- **Os investidores ficam presos em −1000 em todas essas rodadas.** É o contágio que prende,
  descrito acima. Ligar a `contagion_pull` volta a fazer sentido quando a trava da construção sair
  do caminho.

## O piso de 1926–27 no perfil `rd1` (estudo, 2026-12-05)

Pedido do orquestrador: no perfil `rd1` (`rules-together.pt-BR.md`), 12 de 15 países grandes têm a
confiança dos investidores em −1000 já em 1926–27, antes de qualquer crise
(`calibration-econ.pt-BR.md`, item 5). A pergunta era qual termo empurra para baixo e o que a faixa
morta deveria ter segurado.

### Medido: a sonda mês a mês de 1925 a 1928

Perfil `rd1`, binário do ramo `rd1/profile-on` sobre o `main` `cae6cabd`, 4 anos, sonda dos EUA, do
Reino Unido e da Alemanha (`--probe USA,GBR,GER@1925-1928`). As saídas ficam fora do repositório, em
`~/Projects/bf-study-data/conf-floor/`. São duas etapas, e nenhuma é a crise, a dívida privada ou o
juro.

**1. O empurrão sem faixa morta (Reino Unido e Alemanha).** De outubro de 1925 a fevereiro de 1926 o
lucro das plantas fica de 0,2 % a 3 % abaixo da tendência de dois anos: perdas de 2 a 31 por mil.
Com λ = 2,25 e sem faixa, cada mês tira de 45 a 70 pontos.
- Reino Unido: de +39 (agosto de 1925) a −228 (fevereiro de 1926).
- Alemanha: de +39 a −336 no mesmo período.
- Todas essas perdas cabem na faixa de 50 por mil da `confidence_deadband`. É exatamente o que ela
  seguraria.

**2. O contágio que soma o nível.** É o ponto fixo de "O contágio que prende em −1000". Os únicos
laços de dívida do `rd1` são as dívidas de guerra de 1925 (`data/scenario/1925/war_debts.ron`): a
Alemanha deve à França, ao Reino Unido, à Itália e à Bélgica (plano Dawes), e o Reino Unido deve
aos EUA. O `capital_follows_rate` está fora do perfil.
- A partir de outubro de 1925 o contágio cresce todo mês e passa a recuperação da calma (+16,7 por
  mês). No fim de 1928 ele tira 380 por mês do Reino Unido, 344 da Alemanha e 195 dos EUA.
- O piso chega em setembro de 1926 na Alemanha, em novembro de 1926 no Reino Unido e em fevereiro
  de 1927 nos EUA.
- **Nos EUA o lucro fica acima da tendência em todos os meses de 1925 a 1928,** menos quatro meses
  com perda de 2 a 15 por mil. Os bancos e as famílias, que não recebem contágio, sobem a +111 em
  janeiro de 1927. O investidor vai de +46 (novembro de 1925) a −1000 só pelo contágio que vem do
  Reino Unido, seu único devedor.

### Medido: a contraprova

O mesmo binário e os mesmos 4 anos; a confiança dos investidores.

| Rodada | EUA | Reino Unido | Alemanha |
|---|---|---|---|
| `rd1` | piso em fevereiro de 1927 | piso em novembro de 1926 | piso em setembro de 1926 |
| + `confidence_deadband` | mínimo +5; +161 em dezembro de 1928 | mínimo +5 | mínimo −320 |
| + `contagion_pull` | mínimo −225 | mínimo −229 | mínimo −309 |
| + as duas | mínimo +1 | mínimo −8 | mínimo −128 |

Em 101 anos, com as duas (`calibration-econ.pt-BR.md`, rodada `dz`): 275 pânicos, nenhum país grande
em pânico de 1928 a 1933 e os EUA nunca. PIB do mundo de 2025 +2,3 %, posto de 0,64 para 0,59. A
queda dos EUA de −31 % medida com a `contagion_pull` antes da `construction_loop_fix` não aparece: o
PIB por habitante dos EUA fica em 1,54 vez a referência, contra 1,56 sem as duas.

### Os microestados e o peso por tamanho

Os primeiros pânicos do mundo são de microestados muito frágeis: San Marino, Liechtenstein e
Andorra em março de 1925, com fragilidade de 400 a 1000 por mil. Eles não puxam os grandes:
- **a narrativa já pesa por PIB** (`step_with`, a média do mundo ponderada por `gdp`). Nos EUA, a
  parte da narrativa no contágio de dezembro de 1926 é de cerca de −31, contra −150 que vêm do Reino
  Unido (conta minha, pelos pesos de `confidence.ron` sobre os valores da sonda);
- **o laço de dívida não pesa por tamanho.** O peso de um devedor é a fatia da dívida dele que vai
  ao credor, não o tamanho da dívida perto do credor. Os US$ 4,6 bilhões do Reino Unido são 1000 por
  mil da dívida britânica e pesam cheio sobre os EUA. Um microestado que devesse tudo a um grande
  pesaria o mesmo. No `rd1` nenhum microestado tem dívida entre Estados, então isso não age hoje.

### Os pânicos depois de 2000 com as duas chaves

Na rodada `dz` (101 anos, `rd1` + as duas chaves, hash `4c030e02`) os pânicos crescem depois de
2000: 30 nos anos 2000, 50 nos 2010, 45 nos 2020. Uma segunda rodada igual, com a sonda de
Luxemburgo, Somália, Butão, Nova Zelândia, Suécia, Irlanda, Djibuti e Comores de 1998 a 2025, dá a
mesma hash e mostra o mecanismo.
- **O "pânico" da contagem é a linha do bench:** investidores abaixo de −400 (`confidence_changes`
  em `crates/bf-bench/src/game.rs`). Não é o pânico da regra (`panic_loss`). Cada vez que o país
  volta acima de −400 e cai de novo, conta outro.
- **A causa é perda própria, não contágio.** Em todos os casos olhados o contágio é 0. O lucro fica
  de 6 % a 11 % abaixo da tendência de dois anos por três a cinco meses: Suécia, perdas de 114, 111,
  89 e 73 por mil de janeiro a abril de 2005; Somália, 88 a 98 de outubro a dezembro de 2000;
  Luxemburgo, 41 a 86 no começo de 1998. Acima da faixa de 50, o excesso tira de 90 a 160 por mês, e
  o investidor passa de −400. Bancos e famílias ficam em +660 a +850.
- **Não é ponto fixo.** O investidor volta a subir quando a perda passa: a Somália vai de −443
  (fevereiro de 2001) a −411 (abril). Na rodada inteira, a mediana do tempo abaixo de −400 é de 41
  meses (p90 105). 48 dos 275 voltam a cair em até 12 meses depois de sair, e 36 ainda estão abaixo
  em 2025.
- **São países pequenos e frágeis.** A fragilidade mediana dos que entram depois de 2000 é de 274
  por mil, contra 149 antes. Os que mais repetem são Somália, Butão, Luxemburgo, Comores e Djibuti,
  com 4 cada.

Leitura (conta minha): é o mecanismo previsto, a recessão de um país pequeno sem contágio, e não um
ponto fixo novo. O número e a duração são da calibração: o limiar de −400 da contagem, a faixa, o
λ e o ritmo da recuperação (`recover_months`). A base de crises bancárias de Laeven e Valencia
(FMI), que daria a frequência real, tem termos de uso que ainda não foram lidos.

## A contração da demanda de 1929 (estudo e desenho, 2026-12-22)

Continua "Por que 1929 não chega à confiança", acima, e `depression.pt-BR.md`. Lá ficou medido que não há
queda de venda em 1929. Aqui: qual elo da corrente está mudo, qual falta, e o que fazer. Nenhuma regra
mudou; o código das sondas é só do estudo.

**Resposta curta.** Mesmo com pânico total **imposto** de outubro de 1929 a março de 1933, a economia do
jogo não encolhe: ela cresce. O medo das famílias vira poupança, e a poupança vira obra na mesma semana.
Com dois elos consertados, o mesmo pânico derruba a venda de 7 % a 18 %. Falta depois o que dispara o
pânico: a bolsa.

Perfil `rd1` de 90 chaves, 9 anos (1925 a 1933), sete países lidos (EUA, Alemanha, Reino Unido, França,
Japão, Brasil, China), **uma rodada por caso**. Duas rodadas iguais em regra diferem até 2 % na venda
anual: abaixo disso não há resultado.

### Medido: o pânico imposto, elo por elo

Vendas a preço-base contra a rodada gêmea com confiança neutra.

| Pânico (−1000) em | Vendas, 1930 a 1932 | O que acontece |
|---|---|---|
| investidor | −1 % a +2 % | só sobe a taxa mínima em 8 pontos; o retorno das obras é de 30 % a 50 %, então nada é recusado |
| bancos | −2 % a +2 % | o crédito novo zera, mas a poupança ociosa que ele emprestava é 0,2 % a 1,2 % do PIB |
| famílias | **−2 % a +10 %** | gastam menos, e o fundo de investimento fica 24 % a 64 % maior em 1931 (China, +82 %) |
| os três | −2 % a +9 % | igual ao das famílias |

A causa do sinal trocado está em `week.rs`: tudo o que a família poupa por taxa, inclusive a poupança de
precaução, vai ao fundo na mesma semana. O texto deste documento prevê o contrário ("o consumo cai, a
utilização cai, o lucro cai"). E a tabela de "O estado novo" prevê que a confiança do investidor decida
"quanto do fundo vira obra", o que o código não faz.

### Medido: com os dois elos consertados

Protótipo de estudo, com o mesmo pânico imposto nos três:

- **Guarda:** a poupança de precaução fica com a família, em vez de ir ao fundo.
- **Fundo parado:** o medo do investidor corta na mesma proporção o que o fundo gasta em obra nova.

| Vendas contra a rodada neutra | 1930 | 1931 | 1932 | 1932 (1929 = 100) | sem pânico |
|---|---|---|---|---|---|
| EUA: só a guarda | −2 % | −2 % | −2 % | 115 | 116 |
| EUA: guarda + fundo parado | −7 % | −9 % | −12 % | 102 | 116 |
| Alemanha: guarda + fundo parado | −11 % | −14 % | −15 % | 98 | 114 |
| Reino Unido | −9 % | −9 % | −14 % | 97 | 114 |
| França | −11 % | −11 % | −13 % | 102 | 117 |
| Japão | −10 % | −8 % | −9 % | 102 | 112 |
| Brasil | −18 % | −17 % | −18 % | 97 | 117 |
| China | −11 % | −9 % | −10 % | 101 | 111 |

- **É a primeira contração que nasce da confiança**, e volta sozinha: em 1933, sem o pânico, os EUA vão a
  116 e a Alemanha a 109.
- **Ainda é pequena.** O nível para de crescer por três anos, mas não cai como caiu na vida real. A
  demanda cai 16 % a 26 % em 1932; parte some na fila (abaixo).
- **Efeito a vigiar:** o fundo parado dobra (EUA, +102 % em 1932) e volta de uma vez quando o medo passa.

### Medido: a chave `fear_keeps_money`

Os dois elos da etapa 1, numa chave só, desligada. A poupança de precaução fica com a família em vez de ir
para o fundo de investimento, e o fundo só abre para obra privada a parte que a confiança do investidor
deixa (confiança de −1000 fecha tudo; de zero para cima, nada muda). Perfil `rd1` com `call_up_from_all` e
`essential_men`; uma rodada por caso. O pânico é imposto: as três confianças a −1000 em outubro de 1929,
por um mês, e depois a recuperação natural.

**O dinheiro fecha.** O teste `scared_households_keep_what_the_fund_loses` confere que poupança, fundo e
impostos somam o mesmo, até a última unidade, com e sem a chave. Uma corrida bancária continua destruindo
depósito, pela regra que já existia; com mais dinheiro guardado, há mais depósito exposto a ela.

**A queda e a retomada.** Venda dos setores contra a mesma rodada sem pânico e sem a chave:

| | 1930 | 1937 |
|---|---|---|
| EUA | −14,5 % | −6,3 % |
| Alemanha | −14,9 % | −6,8 % |
| Reino Unido | −9,4 % | −11,7 % |
| França | −11,7 % | −8,8 % |
| Itália | −9,9 % | −9,7 % |
| Japão | −8,6 % | −5,6 % |
| Brasil | −17,2 % | −16,2 % |
| China | −10,6 % | −4,7 % |

Sem a chave, o mesmo pânico faz a venda **subir** de 2 % a 16 %.

- **O dinheiro não fica preso.** A poupança das famílias volta a ±6 % da base em 1932 (Reino Unido,
  −10 %), e o fundo, que chega a sobrar de 70 % a 150 %, volta ao normal em 1932–33.
- **A confiança volta aos poucos.** A do investidor sai de −1000 em 1930 e chega perto de zero em 1936–37;
  a da família fica no fundo até 1932 e está entre −100 e −300 em 1936–37. Na China ela não volta: segue
  entre −640 e −980.
- **O que fica é a perda de capital.** O PIB do mundo fecha a distância devagar:

| PIB do mundo com pânico, contra a mesma chave sem pânico | 1930 | 1933 | 1937 | 1950 | 1965 | 1984 |
|---|---|---|---|---|---|---|
| | −11,1 % | −7,2 % | −5,8 % | −4,9 % | −3,5 % | −3,1 % |

  Metade da distância de 1937 ainda existe em 1984. A explicação provável, não testada, é a obra que não se
  fez nos anos de fundo fechado: o dinheiro volta, mas nada repõe a obra perdida. Reino Unido e França
  fecham por volta de 1955–60; o Brasil segue 9 % abaixo em 1984.

**Sem pânico.** O PIB do mundo muda entre −1,5 % e +0,3 % em sessenta anos (o maior desvio é em 1935), e
a população, no máximo 0,1 %. Nos países grandes o desvio fica quase sempre dentro de ±3 %. Duas exceções:

- **Brasil:** −5,6 % em 1933. A confiança do investidor já está em −584 em meados de 1926 na base; com a
  chave, o fundo fecha, a perda alimenta o medo e ela vai a −1000 em 1927. Volta a −0,4 % em 1940.
- **Países pequenos:** 20 de 83 mudam mais de 5 % em 1935 e 28 em 1984, para os dois lados (Guatemala
  −15 %, Chile −11 %, Kuwait +13 % em 1935). Sem rodadas de controle para eles, não dá para separar o
  efeito da chave do ruído.

**Pendências antes de ligar no `rd1`:**

1. **A cicatriz.** O PIB do mundo ainda está 3,1 % abaixo em 1984. A obra que nunca se repôs é hipótese. O
   teste: comparar, com e sem pânico, as fábricas e as obras paradas em 1930, 1937 e 1950. Se o que faltou
   em 1930 ainda falta em 1950, ela se sustenta. Nenhuma reposição de obra entra antes dessa medida.
2. **A conta do dinheiro do mundo.** O teste de unidade cobre o acerto da semana numa região, não uma
   rodada inteira. Falta uma rodada de 10 anos com pânico em que poupança, fundos, bancos, Estados e
   mercado só variem pelo que as regras criam ou destroem de propósito, com a corrida bancária em linha
   separada.
3. **O ruído dos países pequenos**, com rodadas de controle.
4. **O investidor já assustado em 1926** no Brasil e em outros: achar a causa.

**Para a tela.** O jogador já pode ler as três confianças (`Market::confidence`), a poupança das famílias
(`Pop::savings`) e o fundo (`Market::pool`). Com a chave ligada falta mostrar quanto do fundo está fechado
pelo medo: `Effects::fund_open`, de 0 a 1.

### Medido: os outros freios da crise

- **Fila de demanda.** Em 1929 cada país pede 13 % a 17 % mais do que se produz. A queda come primeiro a
  fila: 30 % a menos no gasto das famílias dos EUA tira 25 % da demanda e só 3 % a 6 % da venda. Um choque
  mundial de 35 % nas famílias e 90 % nas obras já passa da fila e derruba a venda em 36 % a 48 %.
- **Comércio.** O mesmo choque só nos EUA muda a venda dos outros seis em −1,5 % a +1,5 %: ruído. A crise
  não atravessa a fronteira pela mercadoria.
- **Ouro** (`gold_standard`, `payments_settle`, `capital_follows_rate`): muda o nível de alguns países
  (Reino Unido, −7 % na venda), mas não faz queda de 1929 a 1932. Prende investidores perto de −950 desde
  1926, sem efeito na produção, porque os elos acima estão mudos.
- **Emprego** (`jobs_follow_use`): com a contração do protótipo ela já tem o que medir. Contra a mesma
  chave sem pânico, o emprego de 1932 cai 10 % nos EUA, 11 % na Alemanha e no Reino Unido, 12 % no Japão
  e 8 % na China. Sem a chave, contra a rodada neutra, a queda é de 4 % a 7 % nesses países (Brasil,
  12 %).

### Os elos, um a um

| Elo | Situação | O que falta |
|---|---|---|
| Consumo das famílias | existe, **com sinal trocado** | a precaução ficar guardada |
| Investimento | existe, mudo | o medo segurar o fundo, não só a taxa |
| Banco e crédito | existe, mudo | há pouca poupança ociosa para emprestar; a guarda aumenta essa base |
| Dívida e deflação | existe, mudo | a dívida privada só é paga (EUA: 0,43 do PIB em 1929, 0,30 em 1932); nenhum calote, porque nada fecha |
| Comércio | existe, mudo | a queda de um país some na fila dos outros |
| Emprego | existe, desligado | `jobs_follow_use`, depois da contração |
| **Bolsa** | **não existe** | preço da propriedade, que sobe com a euforia e pode cair |
| **Crédito ao consumo e dívida da família** | **não existe** | compra a prazo, que some na crise |
| Salário que não cede | não existe | o salário é parte do valor produzido, então cede antes da vaga |

### O disparo: por que falta a bolsa

O lucro dos EUA está 7 % a 11 % acima da tendência de 1929 a 1932, então a confiança não vê perda. O
desenho atual espera que o juro alto torne ruim a dívida velha; com o juro entre 0 e 0,8 % e a dívida
caindo, isso não acontece. A bolsa dá a perda que falta, e ela nasce das condições: quanto mais longa a
calmaria, mais o preço se afasta do lucro, e menor a decepção que basta para derrubá-lo. Não precisa de
data.

### Decisão DM1: o que fazer

| | O que entra | A favor | Contra |
|---|---|---|---|
| **A** | nada | nada a fazer | nenhuma crise de confiança pode existir, nem a de 2008 |
| **B** | os dois elos: guarda e fundo parado | cumpre o desenho já aprovado; medido | sem disparo próprio, só aparece se algo derrubar a confiança |
| **C** (recomendada) | B, depois a bolsa | a crise nasce da euforia; serve a 1929, 1987 e 2008 | estado novo por país e calibração; **nada medido** |
| **D** | C, mais crédito ao consumo, fila menor e comércio que transmite | a queda se aproxima do tamanho real e atravessa países | a fila é a calibração da economia inteira; longo |

**Recomendação: C, uma etapa por vez, cada uma com chave própria e desligada.**

1. **Os dois elos.** Teste: pânico imposto derruba a venda; confiança neutra não muda nada.
   Feito, desligado: `fear_keeps_money`.
2. **A bolsa.** Um índice por país, puxado pelo lucro e pela confiança do investidor. A queda dá perda ao
   investidor, à família que tem ações e ao banco. Teste sem data: quantos países entram em crise entre
   1928 e 1931 e com que condições.
3. **`jobs_follow_use`**, medida de novo sobre as duas.
4. Só então decidir a D, com o tamanho da queda que faltar.

**O trilho histórico.** A decisão 4, abaixo, diz que a Depressão é só causa, sem pressão. A recomendação
mantém isso. Se depois da bolsa a crise vier fora da janela, o trilho pode empurrar uma **condição** (a
euforia ou o crédito dos anos 20), nunca a queda nem a data; seria uma mudança daquela decisão.

**Limites.** O pânico foi imposto: nada aqui mostra que ele viria sozinho. Uma rodada por caso. O tamanho
da bolsa, da perda e da fatia de famílias com ações não foi proposto porque não foi medido.

## A abertura em repouso (chave `opening_at_rest`, 2026-12-24)

Desligada e neutra; não acrescenta campo ao save. Conta em `crates/bf-sim/src/econ/opening.rs`.

**O defeito.** A semente dimensiona as fábricas como se o fundo de investimento gastasse em manutenção tudo o que recebe,
sem obra e sem serviço de dívida. As regras fazem outra coisa: a cada mês o planejador começa obra com todo o dinheiro
acima do que as obras em andamento ainda custam. O mundo abre com um surto de obras que nenhuma fábrica esperava, e o fim
dele derruba preço e lucro.

**A regra.** O fundo para quando vale as obras em andamento: `P = h·N`, com `N` a obra paga por semana e `h` as semanas de
obra a pagar. Como a manutenção leva 3 % do fundo por semana e o serviço `S` da dívida privada sai antes,
`E − S = N + 0,03·P`, e `P = h·(E − S) / (1 + 0,03·h)`. `E` inclui o dinheiro novo que o banco central empresta aos bancos,
2,5 % do PIB ao ano com preços parados: 1,5 de uma economia que cresce mais 1 de folga da regra do juro. A abertura usa essa
conta em cada país para três coisas:

- o fundo de 1º de janeiro;
- a fila de obras e os bens encomendados, com obras em todos os estágios, repartidos pelo capital privado que já existe,
  fora do campo e das minas;
- a procura que dimensiona as fábricas: a obra e a manutenção do fundo em repouso, no lugar da manutenção sozinha.

A procura inclui também o centésimo da poupança que as famílias gastam por semana. A poupança de abertura não muda: seis
semanas de renda.

**O que a conta não vê.** O medo e a falta de obra que dê lucro seguram o fundo acima de `P`. O planejador escolhe a obra
pelo retorno, fazendas e minas incluídas; a abertura reparte a obra pelo capital que já existe, sem elas. A procura de
máquinas e ferramentas fica acima da que dimensionou as fábricas.

## A bolsa (desenho, 2026-12-22)

Etapa 2 da DM1. As decisões estão no fim; o que entrou no jogo e a medida, em "A bolsa no jogo".

**O que se sabe antes de desenhar** (rd1, medido):

- **A confiança do investidor não serve de euforia.** Nos EUA de julho de 1929 ela está em +26 de 1000, e o lucro
  fica 7 % acima da tendência no ano. Não há euforia para virar nem perda para assustar.
- **O pânico, quando existe, já derruba a venda** com `fear_keeps_money` (acima). A bolsa é o disparo, não o
  tamanho da crise.
- **Bolsa que cai, sozinha, não faz uma Depressão.** Em 17 países ricos, cinco anos depois do início de uma
  recessão com bolha de ações o PIB por pessoa está cerca de 4 % acima do começo, contra 7 % numa recessão comum
  ([FRBSF 2016-27](https://www.frbsf.org/research-and-insights/publications/economic-letter/2016/09/equity-and-housing-bubbles-and-consequences/)).
  Se o jogo der uma Depressão, tem de ser por banco, dívida e ouro.

### A regra

Por país, uma vez por mês, sem sorteio e sem data:

1. **Valor.** O lucro das fábricas na tendência de dois anos, que já existe. Lucro que cresce sobe o preço sem bolha.
2. **Esperança.** Quem compra espera que o preço suba como subiu nos últimos doze meses. É o que as pesquisas com
   investidores mostram ([Greenwood e Shleifer](https://nber.org/system/files/working_papers/w18686/w18686.pdf)) e
   a base do modelo de bolha de [Barberis e outros](https://nber.org/system/files/working_papers/w21944/w21944.pdf).
   Ela pesa mais quanto mais longe está a última crise: é a memória que já existe.
3. **Compra a crédito.** A alta puxa empréstimo para comprar ação, até um teto. Em 1929 o comprador punha
   tipicamente 10 % do preço ([Fed History](https://www.federalreservehistory.org/essays/stock-market-crash-of-1929)).
4. **A virada.** Perto do teto falta comprador novo, a alta perde força e a esperança cai. Juro alto antecipa a
   virada, porque o empréstimo passa a custar mais do que se espera ganhar.
5. **A queda.** Quem deve é obrigado a vender, e a venda derruba mais o preço. Sobe em anos, cai em meses.
6. **A volta.** A dívida zerada para de forçar venda, o preço volta aos poucos para o valor, e a memória da crise
   segura a próxima euforia por décadas.

**Nenhum dinheiro nasce ou some na alta e na queda:** preço de ação é papel. O que age na economia é a perda, que
entra na conta de confiança que já existe: no investidor, pela queda; no banco, pela parte do empréstimo que a ação
não cobre mais; na família, por quem tem ação (BL2).

### Da queda à demissão na cidade

| Elo | Situação |
|---|---|
| preço cai → confiança cai | **a fazer** (esta etapa) |
| confiança cai → a família guarda, o fundo não abre obra → a venda cai | pronto e medido, desligado (`fear_keeps_money`) |
| a venda cai → a fábrica demite | pronto, desligado (`jobs_follow_use`) |
| o demitido fica contado e os movimentos sentem | pronto, desligado (`lost_living`, DEP1) |
| um país assusta o outro | existe pela dívida e pela média do mundo; pela mercadoria, quase nada |

**Medido: com pânico imposto e as três chaves, a demissão aparece, mas dura menos de um ano.** Perfil `rd1`, as três
confianças a −1000 em outubro de 1929 por um mês, uma rodada por caso. Demitidos por 100 pessoas dos ofícios da
cidade (`lost_living`) e emprego deles (julho de 1929 = 100):

| | julho de 1930 | julho de 1931 | emprego em 1930 | a mesma rodada sem pânico, 1930 | com pânico e sem `jobs_follow_use`, 1930 |
|---|---:|---:|---:|---:|---:|
| EUA | 4,1 | 0,3 | 96 | 0,5 | 0,2 |
| Alemanha | 6,3 | 0,4 | 93 | 0,9 | 0,1 |
| Reino Unido | 6,5 | 0,0 | 93 | 0,2 | 0,0 |
| França | 5,1 | 0,1 | 94 | 0,4 | 0,1 |
| Itália | 4,6 | 0,1 | 95 | 0,0 | 0,1 |
| Japão | 4,6 | 0,1 | 95 | 0,1 | 0,0 |
| Brasil | 7,8 | 0,2 | 88 | 1,4 | 0,4 |
| China | 1,8 | 0,0 | 98 | 0,1 | 0,1 |

- **Sem `jobs_follow_use` a DEP1 continua muda** mesmo no pânico. A bolsa sozinha não basta: precisa dela.
- **Falta a duração.** Em 1931 as vagas já voltaram, com a confiança da família ainda no fundo; na história o
  desemprego subiu até 1932–33.

**Por que as vagas voltam em 1931.** Quatro contraprovas do mesmo pânico, uma rodada cada, só estudo:

| Emprego dos ofícios da cidade (julho de 1929 = 100) | EUA, jul/30 | jul/31 | jul/32 | Alemanha, jul/30 | jul/31 | jul/32 |
|---|---:|---:|---:|---:|---:|---:|
| pânico de um mês | 96 | 101 | 101 | 93 | 98 | 98 |
| o fundo não abre obra até o fim de 1932 | 96 | 98 | 98 | 93 | 94 | 94 |
| pânico mantido até o fim de 1932 | 96 | 98 | 98 | 93 | 94 | 94 |
| a reserva da família não volta ao consumo | 74 | 52 | 36 | 63 | 36 | 23 |

1. **A família para a queda, já em maio de 1930 nos EUA.** Ela guarda mais da renda, mas gasta 1 % da reserva por
   semana. A reserva cresce, o gasto dela cresce junto, e a venda para de cair com a confiança em −1000. A última
   linha tira essa volta por inteiro e a economia desaba: mostra o tamanho do freio, não é valor para usar.
2. **A obra faz a recuperação.** Ela volta no mês em que o investidor sai de −1000 (outubro de 1930 nos EUA,
   dezembro na Alemanha e no Brasil). O medo fecha uma **parte do fundo**, e parado o fundo dobra (EUA: 77 bilhões
   em setembro de 1929, 163 um ano depois). Com a confiança em −953, abrir 5 % dele já paga 17 bilhões de obra,
   quase o de agosto de 1929 (18).
3. **Quem sai da conta foi quase sempre recontratado.** Do pico até julho de 1931, 12 % a 27 % da queda do estoque
   é gente que se acomodou na rua (a regra tira 4 % por mês); o resto é vaga nova. Os ofícios da cidade não
   perderam gente para o campo: cresceram de 1 % a 2 % nos oito países.
4. **Numa crise longa seria o contrário.** Com o pânico mantido até 1932, a acomodação explica de 56 % a 72 % da
   queda em seis dos oito países (Brasil 39 %, China 35 %): nos EUA o estoque cai de 1,45 para 0,42 milhão com só
   0,62 milhão de vagas novas. Se a crise passar a durar, os 4 % por mês escondem o desempregado antigo.

A parte acomodada é conta sobre a soma do país (4 % do estoque de cada mês), aproximada. "Não abre obra" também
fecha o empréstimo ao exterior.

### Ensaio fora do jogo

Um programa à parte leu o lucro mensal do jogo (rd1, 1926 a 1950, sete países) e fez só os passos 1 a 6, **sem
devolver nada à economia**. As forças são valores de desenho, escolhidos numa grade, sem fonte.

- **A bolha nasce e estoura sozinha**, sem queda do lucro e sem data. A queda vai de 46 % a 85 %, conforme a força; a do índice Dow
  Jones foi de 89 %, de setembro de 1929 a julho de 1932 (Fed History).
- **Começando 1925 sem esperança, ela vem tarde:** o pico dos EUA cai entre 1934 e 1942, e o dos outros vai de 1933
  a 1947. Em alguns países não há bolha antes de 1950.
- **Começando com a esperança de quem já viu a bolsa subir 20 % a 30 % ao ano**, e com a força mais alta da grade,
  o pico cai entre o fim de 1928 e meados de 1929 em cinco dos sete países. **Era um palpite, e a fonte o desmente:**
  a alta de 1924 foi de 2 % a 15 % em quase todos os países (tabela abaixo).
- **Com a alta de 1924 medida, a crise não cai em 1928–31.** O pico dos EUA fica em 1941 ou 1942 nas três forças. Só
  a Itália, que subiu 41 %, tem pico em 1928, nas duas forças mais altas. A BL1 dá um ponto de partida verdadeiro, não
  a data.

### A alta de 1924 (BL1)

Variação de dezembro de 1923 a dezembro de 1924; o cálculo da variação é nosso.

| País | Alta | Fonte | Licença |
|---|---:|---|---|
| EUA | 10,5 % | 103 ações, [Survey of Current Business, fev. 1925](https://apps.bea.gov/scb/issues/1925/scb-1925-february.pdf), p. 143 | obra do governo dos EUA |
| Reino Unido | 4,2 % | [Federal Reserve Bulletin, fev. 1925](https://fraser.stlouisfed.org/files/docs/publications/FRB/1920s/frb_021925.pdf), p. 120 | sem direito autoral nos EUA |
| Itália | 41,3 % | [Federal Reserve Bulletin, mar. 1925](https://fraser.stlouisfed.org/files/docs/publications/FRB/1920s/frb_031925.pdf) | a mesma |
| Canadá | 6,0 % | [Canada Year Book 1927-28](https://www66.statcan.gc.ca/eng/1927-28/192708400798_p.%20798.pdf), p. 798 | aberta, Statistics Canada |
| Noruega | 14,8 % | [Statistisk årbok 1926-27](https://www.ssb.no/a/histstat/aarbok/1926-1927.pdf), p. 94 | CC BY 4.0 |
| Dinamarca | 5,0 % (média do ano) | [Statistisk Aarbog 1926](https://dst.dk/pubfile/13804/hel), p. 107 | CC BY 4.0 |
| Suécia (começa em zero até confirmar) | 10,8 % | [Riksbank, vol. II, tabela A6.5](https://www.riksbank.se/globalassets/media/forskning/monetar-statistik/volym2/chapter6_-volume2_140613.pdf) | **a confirmar** |
| França (começa em zero até confirmar) | 2,0 % | [NBER m11024](https://data.nber.org/databases/macrohistory/rectdata/11/m11024.dat) | **sem licença declarada** |

- **O índice pesa:** as 25 industriais dos EUA subiram 23,3 %. Com elas e a força mais alta da esperança, o pico dos
  EUA vai para fevereiro ou março de 1929, com ou sem humor; nas outras duas forças continua em 1941 ou 1942. **A
  escolha é pela cobertura, não pela data:** vale o índice de 103 ações, o mais amplo, como nos outros países.
- **Alemanha:** não há dezembro de 1923 comparável, e a bolsa caiu forte no meio de 1924. Conta como sem fonte.
- **Suíça:** há fonte (6,9 %), mas a licença proíbe uso comercial; não entra.
- **Procurados, sem fonte:** Japão, Países Baixos, Bélgica, Austrália, Áustria e Tchecoslováquia.
- **Ainda sem busca própria:** Espanha, Índia, Brasil, Argentina, África do Sul, Hungria e Polônia.

### Quem tem ação (BL2)

| | Ano | Acionistas | Da população |
|---|---|---:|---:|
| EUA | 1927 | 3,3 milhões | 2,8 % |
| EUA | 1929 | 4 a 7 milhões (os autores chamam de palpite) | 3,4 a 5,8 % |
| Reino Unido | 1911 | 1,1 milhão | 2,4 % |
| Reino Unido | 1941 | 1,25 milhão | 2,6 % |

Fonte: [Rutterford e Sotiropoulos, 2017](http://dpsotiropoulos.com/wp-content/uploads/2017/04/Rutterford-J-Sotiropoulos-DP_2017_The-rise-of-the-small-investor-in-the-US-and-UK-1895-1970.pdf),
tabela 2. Para os outros países não achei número.

**A família perde pouco direto.** Contando um acionista por família de quatro, são cerca de 11 em cada 100 famílias
nos EUA (conta minha). O caminho da queda até a loja é o medo de quem não tem ação: depois de outubro de 1929 caiu a
compra de bens duráveis e a de perecíveis subiu um pouco, e a autora atribui isso à incerteza sobre a renda
([Romer, 1990](https://eml.berkeley.edu/~cromer/Reprints/CRomerQJE1990.pdf)).

### O humor: medo que gera medo

Pedido do dono (2026-12-22): medo e otimismo às vezes não têm fundamento, um alimenta o próximo, e isso pesa mais nas
crises.

**O que as fontes sustentam:**

- **[Lux, 2009](https://www.kielinstitut.de/fileadmin/Dateiverwaltung/IfW-Publications/fis-import/a2242eee-e9cd-4625-a739-f910ecc050d4-kwp_1514.pdf):**
  as pessoas trocam de lado conforme a maioria. A força da imitação é α1. Abaixo de 1 a opinião volta ao centro;
  acima de 1 formam-se maiorias otimistas ou pessimistas. Entre investidores alemães, por semana, o humor curto tem
  α1 = 1,055 e o de médio prazo 0,629.
- **[De Grauwe e Ji, 2020](https://discovery.ucl.ac.uk/10092038/7/Ji_1-s2.0-S0014292120300271-main.pdf):** o otimismo
  aumenta a produção e a produção o confirma. O humor passa muito tempo perto de zero e às vezes vai ao extremo.
- **[Bordalo e outros](https://www.nber.org/papers/w22266):** a pessoa exagera a notícia recente.
- **[Guiso e outros](http://www.eief.it/files/2013/09/wp-22-time-varying-risk-aversion.pdf):** um filme de terror
  aumenta a aversão ao risco, o que aponta para medo e não para cálculo. O efeito vem de quem não gosta de terror.

**O que o Lux não sustenta:**

- **A alta do preço não explica o humor** nos dados dele (−0,014, com erro de 0,107). Ele cita estudos dos EUA e de
  Xangai com o resultado contrário.
- **O humor que move o preço é o de médio prazo**, com α1 abaixo de 1. O curto, acima de 1, não tem efeito
  significativo.
- **As maiorias se desmancham sozinhas por sorteio** entre um número finito de pessoas (68 na conta dele). Na equação média, sem
  sorteio, isso não acontece: com α1 acima de 1 o humor só vira com notícia contrária.

**A regra ensaiada.** Um humor x por país, de −1000 a +1000. Por mês, Δx = ν·[(1−x)·e^U − (1+x)·e^−U], com ν = 0,1 e
U = α1·x + notícia + distância até a média dos países. A notícia é a alta de doze meses menos o juro, e o lucro contra a
tendência; as demissões ficaram fora do ensaio. No α1 variável, ele sobe com o tamanho da surpresa recente e volta
aos poucos (4 % por mês). **O α1 variável é escolha de desenho, não estimativa de nenhum artigo**, como são os pesos.

**Ensaio fora do jogo**, rd1, 1926 a 1950, oito países, largada com a alta de 1924 (zero onde não há fonte):

| | Quedas de mais de 40 % por país | Países sem nenhuma queda |
|---|---:|---:|
| só esperança (3 forças) | 0,62 | 38 % |
| **humor no lugar da esperança** (12 casos), α1 = 0,63 | 0,12 | 88 % |
| o mesmo, α1 = 1,2 | 0,04 | 96 % |
| o mesmo, α1 variável de 0,63 a 1,5 | 0,12 | 88 % |
| **humor somado à esperança** (12 casos), α1 = 0,63 | 0,71 | 29 % |
| o mesmo, α1 = 1,2 | 0,74 | 26 % |
| o mesmo, α1 variável de 0,63 a 1,5 | 0,72 | 28 % |

- **O humor não substitui a esperança.** Ele tem teto: quando todos já são otimistas, para de empurrar, e a bolha
  quase some. A esperança cresce com a própria alta, e é ela que faz a bolha. Não dizem o mesmo: a esperança é uma
  conta sobre o preço dos últimos doze meses; o humor é quantos acreditam.
- **α1 fixo acima de 1 não presta.** Com o lucro parado, um empurrão de seis meses deixa o humor em 0,66 (α1 = 1,2) ou
  0,86 (1,5) vinte anos depois, para cima ou para baixo. É o mesmo defeito do contágio que prendia.
- **α1 variável faz o que foi pedido.** Com força média, o fundo do humor dos EUA vai a −0,91, contra −0,74 com 0,63
  fixo, e ele leva 41 meses para voltar a −0,2, contra 30. Voltou em todos os países que tiveram medo. O mesmo
  empurrão com lucro parado some em cinco anos.
- **Ele não muda a data.** Com a alta de 10,5 %, o pico dos EUA fica em 1941 ou 1942 em todos os casos com esperança e
  queda, com ou sem humor.
- **E não faz uma Depressão.** Com o pânico mantido até o fim de 1932 a queda do emprego não fica mais funda (tabela
  acima). O humor dá medo mais longo; quem desfaz a crise é a reserva que volta a ser gasta.

Os números são de desenho e o ensaio não devolve nada à economia: ele não mede o laço de De Grauwe e Ji, em que a
produção confirma o humor. Isso só o jogo mede,
e por isso a data do pico no ensaio não é previsão.

**Sem contar a mesma perda duas vezes:** o humor age no preço da ação. A confiança lê só a perda que o preço causou,
nunca o humor. Conta inteira, com tabela no lugar da exponencial, para dar o mesmo resultado em qualquer máquina.

### Depois da bolsa: o gasto com medo

- **Os dois freios parecem ter a mesma forma** (hipótese): o medo faz crescer uma reserva, da família e do fundo, e o
  gasto é uma parte fixa dela, então a reserva desfaz o medo. A candidata é uma regra só: com medo, o gasto segue o que
  entra no mês, não o que está guardado. Medir a família e o fundo separados e juntos.
- **Os 4 % por mês da DEP1 ficam pendentes**, para rever quando a crise durar mais de um ano. Nesse ritmo, 39 % dos
  demitidos saem da conta em um ano sem achar vaga. As fontes mostram muita gente parada por mais tempo:

| Desempregados há mais de um ano | |
|---|---:|
| Reino Unido, segurados homens, junho de 1932 | 17,3 % |
| Reino Unido, segurados homens, junho de 1936 | 26,6 % |
| Massachusetts, censo de 1934 | 63 % |
| EUA, homens, 1940, sem e com quem estava em frente de trabalho | 33 % e 41 % |

Fontes: [ANU, documento 2012-01](https://cbe.anu.edu.au/researchpapers/CEH/WP201201.pdf), tabelas 3 (de Thomas, 1988)
e 4; [Margo, 1993](https://fraser.stlouisfed.org/title/journal-economic-perspectives-1167/employment-unemployment-1930s-2391/fulltext),
p. 43. São proporções do estoque, não a taxa de saída por mês, e ainda não dão um número para a regra.

### Custo e tela

- **Save 88:** quatro ou cinco números por país (preço sobre o valor, esperança, empréstimo, humor e a surpresa
  recente). Conta minha: poucos KB em 2 MB, e tempo desprezível por ser uma conta mensal por país. Os dois serão medidos.
- **Para a tela:** preço sobre o valor, alta em doze meses, quanto foi comprado a crédito e a perda do mês em cada
  confiança. O jogador vê a bolha antes de ela estourar.
- **O gráfico do humor** (pedido do dono, para o jogador avançado): por país e por mês, o humor, o preço sobre o valor
  e o que mais pesou no humor (notícia, imitação ou outros países), para a tela explicar cada subida e cada queda.
  Conta minha, a uns 5 bytes por mês e com 83 países: 0,5 MB em 101 anos, um quarto do save de 1930. **Proposta:** mês
  a mês nos últimos dez anos e um ponto por ano no resto, perto de 0,1 MB. Fica com as séries anuais, fora do hash.
- **O que o jogador pode fazer:** subir o juro, que já existe. Um limite legal de compra a crédito fica para depois.

### Decisões

**BL1. De onde vem o otimismo de 1925?** Decidida em 2026-12-22: **B**.

| | O que entra | A favor | Contra |
|---|---|---|---|
| **A** | tudo começa em zero | nenhuma condição posta à mão | a crise vem nos anos 30 ou 40, quando vem |
| **B** (recomendada) | cada país com bolsa começa 1925 com a alta que ela teve em 1924, com fonte | é dado de partida, como a dívida e o tesouro; a queda continua sem data e o jogador pode evitá-la | só há fonte para oito países; no ensaio não basta para 1928–31 |
| **C** | A ou B, e a força ajustada até a crise cair em 1928–31 | acerta a data | força a história pelo número; contra a regra de não calibrar pelo placar |

**BL2. Quem perde quando a bolsa cai?** Decidida em 2026-12-22: **B**.

| | Quem | Efeito |
|---|---|---|
| **A** | só o investidor | a obra para e a família só sente pelo emprego; não medido em separado |
| **B** (recomendada) | o investidor, o banco pelo que emprestou e a família na parte que tem ação | é o caminho de 1929; a parte das famílias só tem fonte para EUA e Reino Unido |

**HM1. Como entra o humor?** **B**, pelo pedido do dono de 2026-12-22.

| | O que entra | A favor | Contra |
|---|---|---|---|
| **A** | o humor no lugar da esperança | um estado a menos | a bolha quase some: 88 % dos casos sem queda |
| **B** (recomendada) | o humor somado à esperança, com a imitação mais forte na crise | medo mais fundo e mais longo, que sempre volta | a imitação variável é desenho nosso, sem estimativa |
| **C** | somado, com a imitação fixa em 0,63 | é o número que o Lux mediu no humor que move o preço | na crise, o medo não se alimenta mais do que na calmaria |

**BL1a. E o país com bolsa e sem fonte de 1924?** **A**, decorre da BL1.

| | O que entra | A favor | Contra |
|---|---|---|---|
| **A** (recomendada) | começa em zero, e ganha o número quando houver fonte | nada inventado | Alemanha e Japão largam sem otimismo |
| **B** | começa com a média dos que têm fonte | largada parecida para todos | é número sem dado do país |

**Como se mede depois**, com `tools/bench/cases.py`: quantos países entram em crise por década de 1925 a 2025, com
que condições, quantos entre 1928 e 1931, e se há queda de bolsa sem Depressão, como em 1987.

### A bolsa no jogo: a chave `share_market` (2026-12-23)

Desligada e neutra; precisa de `confidence`. Save 88. Regra em `crates/bf-sim/src/econ/shares.rs`, números em
`data/economy/shares.ron`. São os passos 1 a 6 acima, sem o humor, que terá chave própria.

**Como a perda chega à economia.** O investidor perde a queda da ação além da queda do lucro, que a confiança já
conta. O banco perde a parte do empréstimo que a ação não cobre mais. A família perde pela parte que tem ação. Ação
que sobe menos que o lucro não é perda. Uma queda de 40 % desde o topo conta como crise para a memória.

**Medido.** Perfil `rd1`, 36 anos (1925 a 1960), quatro repetições por caso, doze países acompanhados. Primeira queda
grande de cada um, do topo ao fundo, com o lucro incluído:

| País | Topo, do mais cedo ao mais tarde | Queda |
|---|---|---:|
| Itália | set. 1927, nas quatro | 56 a 57 % |
| Alemanha | jun. 1934 a set. 1935 | 68 % |
| Canadá | jan. a jul. 1936 | 69 a 70 % |
| Noruega | jul. 1938 a jun. 1939 | 70 a 74 % |
| Reino Unido | set. 1939 a jan. 1940 | 68 a 71 % |
| **EUA** | **out. 1941 a jan. 1942** | **75 a 76 %** |
| Índia britânica | fev. 1942 a mai. 1950 | 70 a 79 % |
| Japão | fev. 1943 a nov. 1945 | 76 a 77 % |
| Dinamarca | abr. 1943 a out. 1947 | 73 a 76 % |
| China | mai. 1949 a jan. 1950 | 77 % |
| França | mai. 1950 a jan. 1951 | 78 a 79 % |
| Brasil | jun. 1952 a jan. 1957 | 76 a 78 % |

- **A bolha nasce e estoura sozinha no jogo**, sem data escrita: 1,4 queda de 40 % ou mais por país em 36 anos. O
  preço chega a no máximo 1,2 a 1,4 vez o valor.
- **A data dos EUA fica em 1941–42**, como no ensaio. Só a Itália cai nos anos 20. Nenhuma força foi mexida para
  mudar isso.
- **Sozinha, a bolsa quase não faz crise.** Na queda de 75 % a confiança do investidor americano só desce de 49 para
  5 a 9, de 1000. O motivo é o ritmo: a queda leva cerca de quatro anos, perto de 5 % por mês no pior trecho, e a
  confiança ignora perda mensal de até 5 % (`confidence_deadband`, ligada no `rd1`). Em 1929 a bolsa americana caiu 89 %
  em menos de três anos.
- **O PIB não sente.** Dos seis números escolhidos antes da rodada, só o PIB do mundo em 1935 sai do ruído (−0,6 %).
  Vem dos EUA, −2,0 a −2,7 % nas quatro repetições, só naquele ano. A ação americana não estava caindo e a confiança
  do investidor era a mesma com e sem a chave. **A causa não foi encontrada.**
- **Com `fear_keeps_money`** as datas mudam pouco e há 1,4 queda por país. O PIB do mundo em 1935 fica 1,3 % menor;
  só o medo, sem bolsa, já tira 1,2 %.

**O que falta para uma crise perto de 1929**, sem mexer na força para acertar a data:

- **Queda em meses, não em anos.** O desenho pede que ela seja mais rápida que a subida; ela é, mas ainda lenta. A
  venda cresce com a parte comprada a crédito, mas quem já deve mais do que a ação vale não é obrigado a vender tudo.
- **Lucro dos anos 20.** Nos EUA do jogo a alta perde força em 1928 e só volta em 1931.
- **Crédito e juro.** O empréstimo para ação não disputa dinheiro com a obra, e o juro não reage à bolha.
- **Alta de 1924 para mais países:** só seis entram com número. Suécia e França começam em zero até a licença ser
  confirmada, e os demais, sem fonte, também.

**Limite.** Todo país do jogo tem preço de ação, mesmo os que não tinham bolsa em 1925. Sem alta de partida, eles
só fazem bolha com lucro crescendo por anos.

**Custo.** 0,001 % mais instruções em seis anos simulados (um thread, contador do processador). O save de 1930 fica
em 2,0 MB com e sem a chave.

**O que a tela pode mostrar**, por país, em `GameWorld::shares.markets`:

| Campo | O que é |
|---|---|
| `price` | preço sobre o valor (1 milhão = no valor) |
| `hope` | ganho por mês que o comprador espera |
| `loan` | parte do preço comprada a crédito |
| `from_top` | preço contra o último topo |
| `change` | variação do mês |

Exemplo: "Ações 20 % acima do que o lucro justifica; 60 % compradas a crédito".

### O humor no jogo: a chave `market_mood` (2026-12-23)

Desligada e neutra; precisa de `share_market`. Save 89. Regra em `crates/bf-sim/src/econ/mood.rs`, números em
`data/economy/mood.ron`. É a regra de "O humor: medo que gera medo", com a imitação que varia: 0,63 em tempo calmo,
a medida de Lux, até 1,5 depois de um susto, valor nosso. O susto some 4 % por mês.

**Como entra na economia.** O humor só empurra o preço da ação, até 5 % por mês antes da memória e do empréstimo. A
confiança lê a perda que o preço causou, nunca o humor, então o mesmo medo não conta duas vezes.

**Medido.** Perfil `rd1`, 36 anos (1925 a 1960), quatro repetições por caso, doze países acompanhados:

| | só a bolsa | com o humor |
|---|---:|---:|
| Quedas de 40 % ou mais, por país | 1,4 | 1,6 |
| Queda dos EUA, do topo ao fundo | 75 a 76 % | 86 % |
| Topo dos EUA | out. 1941 a jan. 1942 | jan. a out. 1941 |
| Pior queda dos EUA em doze meses, mediana | 46 % | 55 % |
| Fundo da confiança do investidor nos EUA, na queda (de 1000) | 5 a 9 | −541 a −383 |

- **A crise fica mais funda, que é o pedido.** O Reino Unido, a Alemanha e o Canadá chegam a −1000 nas quedas dos
  anos 50, no caso com humor.
- **O medo se alimenta e depois passa.** Em 85 % dos meses o que mais pesa no humor é a imitação. Um medo forte
  (humor abaixo de −50 na escala de −100 a 100) leva 50 meses, na mediana, para voltar acima de −20, e 59 no pior dos
  56 casos terminados. Os que ainda estavam abertos em 1960 tinham no máximo 32 meses.
- **O PIB de 1950 não se mexe** (EUA, Reino Unido, Itália e mundo dentro do ruído). O do mundo em 1935 sobe 0,5 %,
  fora do ruído. Junto com `fear_keeps_money`, o mundo perde 1,0 % em 1935 e 0,5 % em 1950, os dois fora do ruído.
- **A data não muda:** só a Itália cai nos anos 20, em 1928.

**Custo.** As instruções não sobem de forma que se meça (menos de 0,02 % de diferença em seis anos). O save de 1930
fica em 2,0 MB.

**O gráfico para o jogador**, em `GameWorld::mood.of(país)`, só leitura (`None` com a chave desligada):

| Campo | O que é |
|---|---|
| `now.mood` | humor do mês, de −1 milhão (todos com medo) a 1 milhão (todos com esperança) |
| `now.cause` | o que mais pesou: notícia, imitação ou outros países |
| `chart.points()` | ano, mês e ponto: humor de −100 a 100, preço em % do valor e a causa |

Os últimos dez anos são mês a mês; antes disso fica um ponto por ano, o de dezembro. O gráfico é só registro: nenhuma
regra o lê e a hash o deixa de fora.

**A notícia da queda (ET4, dono, 2026-12-26).** Quando a bolsa da maior economia do mundo completa a primeira queda de
40 % desde o pico (`crash`, a mesma marca do gráfico), o painel lateral mostra por doze meses "Multidão diante de um
prédio": o homem no alto era um operário trabalhando. É só cor. Ela é lida do gráfico, não muda a simulação e não grava
nada no save. Sai para qualquer país que o jogador controle, só com `share_market` e `market_mood` ligadas. Dez anos
depois, uma queda que coube entre dois dezembros some do gráfico, e a queda seguinte volta a dar a notícia.

## Decisões do dono

Todas decididas em 2026-11-16, como recomendado:

1. ~~Três confianças por país~~: investidor, banco e família.
2. ~~Dívida privada~~: entra como estoque novo.
3. ~~Ciclo sem choque externo~~: sim (Minsky).
4. ~~Janela da crise~~: não se crava data. Rodando sozinho, a crise vem na janela (início entre
   1928 e 1931); uma intervenção grande do jogador pode evitá-la, adiantá-la ou atrasá-la. A
   entrada histórica da Depressão (`history-rails.pt-BR.md`, fio 1) não soma pressão histórica: é
   só causa.
5. ~~A IA aprende com a crise~~: sim, pela memória da crise, sem data.

Decididas em 2026-12-22, como recomendado: DM1 = C, a contração da demanda; BL1 = B, cada país com bolsa começa
1925 com a alta que ela teve em 1924, com fonte; BL2 = B, perdem o investidor, o banco pelo que emprestou e a família
na parte que tem ação. No mesmo dia o dono pediu o humor e o gráfico dele (seção "A bolsa"). HM1 = B, pelo pedido
do dono de 2026-12-22: o humor soma-se à esperança e pesa mais na crise. BL1a = A, decorre da BL1: país sem fonte
começa em zero.
