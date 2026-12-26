# A Depressão e quem perde o sustento (estudo, 2026-12-22)

Estudo; a regra que saiu dele está na seção 5. Pergunta: por que o jogo não tem desemprego na
Depressão, e como ele deveria representar quem perde o sustento? "Medido" é saída de rodada; "conta minha" é derivado aqui.

## 1. O alvo, com a base de cada série

As séries não se comparam sem a base. A mesma crise dá 36 % ou 24 % nos EUA, conforme quem se conta.

| País | Base da série | 1929 | 1932 | Pico | Fonte |
|---|---|---:|---:|---:|---|
| EUA | trabalhadores fora da agricultura (estimativa) | 5,3 % | 36,3 % | 37,6 % (1933) | Lebergott, em [EH] tab. 1.1 |
| EUA | força de trabalho civil inteira | 3,2 % | 23,6 % | 24,9 % (1933) | Lebergott, em [M] |
| Alemanha | indústria (sindicatos, nível do censo de 1933) | 13,3 % | 43,8 % | 43,8 % (1932) | Galenson e Zellner, em [EH] |
| Reino Unido | segurados, cerca de dois terços dos assalariados | 10,4 % | 22,1 % | 22,1 % (1932) | seguro-desemprego, em [EH] |
| França | indústria (estimativa pelo censo de 1931) | 1,0 % | 15,4 % | 15,4 % (1932) | Galenson e Zellner, em [EH] |
| Itália | assalariados da indústria | 5,8 % | não lido | 15,1 % (1931, último ano da tabela) | conta minha sobre [W] tab. XXXVI |
| Japão | assalariados cobertos pela estimativa oficial | 4,3 % | 6,9 % | 6,9 % (1932) | Departamento Social, em [K] tab. 5 |

- **Na economia inteira a taxa é bem menor.** Média de 1930–38 pela força de trabalho inteira
  (Maddison) contra a da indústria: Alemanha 8,8 % e 21,8 %; Reino Unido 9,8 % e 15,4 %; EUA 18,2 % e
  26,1 % ([EH] tab. 1.2). [EH] julga a de Maddison baixa demais e põe a verdade entre as duas.
- **França:** no máximo 1 milhão, menos de 5 % da força de trabalho; o trabalho em tempo parcial
  valia mais 1,3 milhão em meados de 1935. A volta ao campo como válvula é "um mito" ([H]).
- **Japão:** a série oficial é contestada como baixa; [K] discute cerca de 10 %.
- **Itália:** a série conta candidatos sem colocação, e [W] supõe que registra 80 % dos parados.

### Dois países agrários: preço e dívida, não vaga

Não achei taxa de desemprego utilizável para nenhum dos dois. O choque aparece em outro lugar:

| | Bulgária ([N] tab. 4) | Brasil ([A]) |
|---|---|---|
| Preço agrícola | 121 em 1929, 50 em 1933 (1926 = 100): −59 % | café Santos 4 de 11 para cerca de 4 pence por libra |
| Preço industrial | 101 para 73: −28 % | não lido |
| Poder de compra do agricultor | 120 para 68: −43 % | termos de troca −44 % entre 1928 e 1931 |
| Produção | o camponês produziu mais para manter a renda | PIB −5,3 % até 1931 e +7,7 % em 1933, contra 1929 |
| Dívida | títulos protestados: 200 mil em 1928, 350 mil em 1931 | cafeicultor não paga o adiantamento |
| Política | perdão de dívida é bandeira do governo de 1931; duas leis em 1932 | não estudada aqui |

## 2. O caminho no modelo: a fábrica não perde venda

**Rodadas** (rd1 de 90 chaves, main `a08d7961`, 13 anos, uma por caso, com sonda mensal):

- `base` e `use` (`jobs_follow_use`: a fábrica demite 15 % do excesso por mês; desligada no rd1);
- `shock` e `shockuse`: as mesmas com um choque artificial, só do estudo. De outubro de 1929 a março de
  1933 as famílias do mundo todo gastam 15 % menos do orçamento e as obras compram 60 % menos. São
  valores escolhidos para testar o caminho, não uma calibração.

**São dois defeitos, em série.**

1. **Na produção e na demanda.** Na `base` não há contração. De 1929 a 1932 as vendas a preço-base sobem
   11 % (China) a 18 % (Romênia) nos dez países; nos EUA, 16 %. A fábrica não tem por que demitir.
2. **Na demissão.** Com o choque, as vendas de 1930 ficam 2 % a 11 % abaixo da rodada gêmea, e o emprego
   quase não reage no ano. Só com `jobs_follow_use` a queda de venda vira demissão.

| Medido | `base` | `shock` | `shockuse` |
|---|---:|---:|---:|
| Vagas perdidas por mês em 1930, EUA (% dos empregados) | 0,09 | 0,10 | 0,23 |
| O mesmo, Alemanha | 0,10 | 0,08 | 0,43 |
| Emprego em 1932, Alemanha (1929 = 100) | 101 | 100 | 93 |
| O mesmo, Japão | 108 | 101 | 90 |
| Trabalho de rua em 1932, Alemanha (% da força de trabalho) | 0,8 | 1,2 | 8,6 |
| Parados que não são camponeses, 1932, máximo dos dez países | 0,5 % | 0,8 % | 1,3 % |

A perda é a queda líquida por estado e profissão, sem os camponeses: trocas dentro da mesma profissão
não aparecem.

**Para onde vão e em quanto tempo.** Para a rua, no mesmo mês. No pior mês de `shockuse` contra `use`,
a Alemanha tem 5,7 pontos da força de trabalho a menos com emprego e 4,9 a mais na rua; os EUA, 4,8 e
4,0. O campo quase não recebe (de −0,7 a +0,5 ponto), e parado fica no máximo 0,5 ponto. O fundo vem de
1 a 4 anos depois do choque na maioria dos países.

**Ligar `jobs_follow_use` não basta:** `use` sem choque não tem crise. E o choque de teste é bem menor que
o real, então os números de `shockuse` não se comparam com a tabela do alvo.

## 3. Quem recebe o choque do campo

- **O preço agrícola não se mexe.** Na `base` ele varia de −2 % a +4 % entre 1929 e 1933. Com o choque,
  cai no máximo 9 % em 1930 contra a gêmea. Na Bulgária histórica caiu 59 %.
- **A renda do camponês já cai, e pelo motivo errado.** Sem crise nenhuma, a renda real por camponês cai
  85 % nos EUA, 73 % na Alemanha e 65 % na China de 1929 a 1933. A causa é a vaga: os camponeses
  empregados em fazenda vão de 3,6 para 1,1 milhão nos EUA e de 14,9 para 4,5 milhões na China. Só o
  método tradicional das fazendas emprega camponês em grande número, e a queda é compatível com a troca
  de método; não separei troca de método de fechamento de fazenda. Onde essas vagas crescem, como na
  Bulgária, a renda sobe 8 %.
- **Essa é a maior perda de vagas do período**, e não passa por nenhum indicador: o camponês sem fazenda
  já contava como parado.

**`revisionism` e `regime_change` podem ler renda ou preço?**

| Leitura | Já existe? | Problema |
|---|---|---|
| Renda real por profissão contra a própria tendência | a renda, sim; a tendência, não | hoje dispararia nos EUA, na Alemanha e na China pela troca de método |
| Preço agrícola contra o nível de preços | sim | parado hoje; só serve quando houver queda |
| `needs_met` (necessidades atendidas) | sim | lê o nível, não a queda |
| `gdp_growth` | sim | cortado em zero: a política não enxerga contração |
| Dívida do camponês | não achei estoque por profissão | precisaria de estado novo |

A leitura que serve aos dois casos é a queda de renda, mas só depois de corrigir a troca de método.

## 4. A decisão: como o jogo representa quem perde o sustento

Custos são **conta minha**, não medidos. Base: 870 estados, save de 2,0 MB, 2,9 s por ano (2 threads).

| Opção | O que é | Save | Tempo por ano | O que muda na política |
|---|---|---|---|---|
| **A. Como está** | todo camponês sem fazenda é desempregado; o demitido some na rua | zero | zero | movimentos crescem pela roça, não pela crise |
| **B. Chave A2** (`own_plot_is_work`) | sai a roça própria, entra toda a rua | zero | desprezível | tira o erro do campo; no fim do século a rua passa sozinha dos 8 % em 90 de 128 países |
| **C. Estoque de demitidos** | quem perde a vaga fica contado como demitido por estado até achar outra ou, aos poucos, virar rua de vez | um número por estado, cerca de 7 KB sem compressão | abaixo de 1 % | o operário da Depressão aparece; o ambulante antigo não; o agricultor continua fora |
| **D. Demitidos e renda perdida** (recomendada) | a opção C para quem tem salário, e a queda da renda contra a própria tendência para quem vive da terra | C mais uma tendência por estado, cerca de 14 KB | abaixo de 1 % | cada um sente a crise como na história: vaga na cidade, preço no campo; `revisionism` volta a ter causa fora da cidade |

**Recomendei a D, e o dono a escolheu.** É a única que cobre a Alemanha e a Bulgária. Ela é gradual e não usa a rua antiga
como sinal de crise.

**O que nenhuma opção faz sozinha.** Todas ficam quase mudas em 1929 enquanto faltar, nesta ordem:

1. a contração da demanda (`confidence.pt-BR.md`, "Por que 1929 não chega à confiança");
2. a fábrica que demite (`jobs_follow_use`, que muda muitos países e ainda pede estudo próprio);
3. o preço agrícola que cai, e a saída dos camponeses das fazendas num ritmo plausível.

## 5. A regra (DEP1, chave `lost_living`, desligada)

O dono escolheu a D em 2026-12-22. Código: `econ/livelihood.rs`; quem lê é `polity/measure.rs`.

- **Na cidade, um estoque de demitidos por estado.** Todo mês entra quem perdeu a vaga, contado só até onde
  mais gente ficou sem vaga: quem foi convocado ou mudou de estado não é demitido. Sai quem as fábricas do
  estado contratam. Do resto, 4 % por mês deixam de contar, porque a rua virou o ofício deles (valor de
  desenho: metade em um ano e meio).
- **No campo, a queda da renda.** Cada estado guarda a tendência da renda real por pessoa de quem vive da terra
  (camponeses e assalariados do campo juntos), que anda 1/60 da distância por mês (valor de desenho: cinco
  anos). A parte da renda que falta para a tendência é a parte dessa gente que conta como sem sustento.
- **Quem lê.** Só o `unemployment` dos movimentos, no lugar da conta de `own_plot_is_work`. Emprego, salário,
  compra, moeda, história e agendas não mudam por ela; o resto do mundo muda só pelo que a política fizer.
- **A conta começa no segundo mês do jogo.** No primeiro dia a renda ainda é a do cenário, e a dos camponeses
  dos EUA é 57 % maior que a da primeira semana simulada. Quando a tendência nascia dali, o campo
  americano aparecia 41 % abaixo dela em 1927 e 36 % em 1929.

**Custo, medido.** Save de janeiro de 1935: 4.156 bytes de 2,06 MB (0,2 %). Tempo: +0,08 % de instruções em 10
anos do `rd1`. A estimativa era de 14 KB e menos de 1 %.

**O que ela conta hoje** (rd1, uma rodada por caso; demitidos por 100 pessoas dos ofícios da cidade / queda da
renda do campo em %, em 1º de janeiro):

| | 1929 | 1931 | 1933 | 1935 |
|---|---:|---:|---:|---:|
| EUA | 0,1 / 4 | 0,0 / 12 | 0,1 / 9 | 0,0 / 5 |
| Alemanha | 0,0 / 6 | 0,1 / 8 | 0,0 / 2 | 0,0 / 0 |
| Itália | 0,0 / 1 | 0,0 / 5 | 0,0 / 16 | 0,2 / 11 |
| Índia | 0,3 / 8 | 0,0 / 12 | 0,0 / 13 | 0,1 / 11 |
| França | 0,0 / 0 | 0,0 / 0 | 0,0 / 0 | 0,0 / 1 |
| Bulgária | 0,0 / 1 | 0,0 / 0 | 0,0 / 0 | 0,0 / 0 |

- **A cidade fica quase muda**, como a seção 4 previa: falta a crise que demite. Com `fear_keeps_money` e
  `jobs_follow_use` ligadas o estoque sobe, mas não passa de 1,0 por 100 nos nove países medidos (EUA, 1938)
  entre 1929 e 1940. A regra não cria a Depressão; ela a conta quando houver.
- **O campo já se mexe.** Juntar camponês e assalariado do campo tira o erro da seção 3: quem troca a roça pela
  vaga na fazenda não conta mais como perda. A queda dos EUA fica em 12 % no pior ano da tabela, e não em 85 %.
- **A Bulgária continua sem crise no campo**, porque o preço agrícola não cai no jogo.

**O que a tela pode mostrar:** por estado, os demitidos ainda sem vaga e quanto a renda do campo está abaixo do
costume (`GameWorld::livelihood`).

## 6. O demitido espera (chave `laid_off_wait`, desligada)

É o primeiro elo da crise: emprego e renda. Precisa de `jobs_follow_use`; sem ela, não faz nada. Código:
`econ/monthly.rs` (`labour_region`), com o estoque da seção 5.

- **A fábrica guarda a equipe inteira até 90 % de uso.** Abaixo disso, as vagas são níveis × uso ÷ 0,90, e ela
  demite 15 % do excesso por mês. É o mesmo 90 % que libera obra nova. Sem essa folga, a ociosidade normal já
  demite: o uso médio é 88 % sem crise nenhuma.
- **O demitido não vai para a rua no mesmo mês.** Ele fica sem trabalho, conta como desempregado e sai do estoque
  quando uma fábrica contrata ou, 4 % por mês, quando a rua vira o ofício dele (valores de desenho da seção 5).
- **Quem lê.** O mercado de trabalho e todos que já leem o desemprego. Os movimentos continuam lendo a conta de
  `lost_living` só com aquela chave ligada; com as duas, o estoque é um só.
- **O save não muda de versão:** o campo é o da seção 5.

**Não ligar ainda.** Medida como estudo em 2026-12-26 (rd1 com `opening_at_rest`, 1925 a 1933, um corte de 9,7 %
do PIB no fundo de obras dos EUA, dois empurrões), a regra faz o desemprego subir 2 pontos com o corte, contra
zero sem ela. A queda do PIB por dólar cortado não aumenta: 1,04 | 1,02, contra 1,07 | 1,08. E, sem corte
nenhum, o PIB dos EUA de 1929 já muda +2,3 | +1,1 %. Antes dela vêm a reposição do que se gasta, o custo próprio
de cada prédio e a falta de serviços.

## Limites

- Uma rodada por caso, sem perturbação; diferenças de 1 ou 2 pontos podem ser ruído.
- O choque é igual no mundo todo e o dinheiro não gasto volta aos poucos pela poupança.
- Faltam a taxa da força de trabalho inteira ano a ano fora dos EUA e uma fonte para os rótulos "não lido".

## Fontes

Só números isolados, com citação; nenhuma série foi copiada para o repositório.

- **[EH]** Eichengreen e Hatton, *Interwar Unemployment in International Perspective*, IRLE, 1988, tabelas
  1.1 e 1.2: <https://irle.berkeley.edu/wp-content/uploads/1988/04/Interwar-Unemployment-In-International-Perspective.pdf>
- **[M]** Margo, "Employment and Unemployment in the 1930s", *Journal of Economic Perspectives*:
  <https://fraser.stlouisfed.org/title/journal-economic-perspectives-1167/employment-unemployment-1930s-2391/fulltext>
- **[W]** Woytinsky, *Three Sources of Unemployment*, OIT, Studies and Reports C 20, 1935:
  <https://zenodo.org/records/3582818>. Conta: 223 mil parados sobre 3.871 mil assalariados em 1929; 607
  sobre 4.014 em 1931.
- **[K]** Kato, "Hidden from View? The Measurement of Japanese Interwar Unemployment":
  <https://osu.repo.nii.ac.jp/record/1265/files/KJ00005316439.pdf>
- **[H]** Hautcoeur, a crise de 1929 na França:
  <http://www.parisschoolofeconomics.com/hautcoeur-pierre-cyrille/1929.htm>
- **[N]** Marinova e Nenovsky, *A Short History of the Great Depression in Bulgaria*, MPRA 118591, 2023, tabelas 4 e 5:
  <https://mpra.ub.uni-muenchen.de/118591/>
- **[A]** Abreu, *The Brazilian Economy, 1928–1980*, PUC-Rio, texto para discussão 433, 2000:
  <https://www.econstor.eu/bitstream/10419/175937/1/td433.pdf>
