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
