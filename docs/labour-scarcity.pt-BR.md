# Escassez de mãos (EW1)

Decisão do dono de 2026-12-21: EW1 = A + B, as duas como chaves desligadas e neutras, medidas
no perfil rd1 antes de entrar nele. O destino da poupança ociosa fica para a calibração.

Decisão EW2 do dono, no mesmo dia: a `migration_to_vacancy` entra no perfil rd1; o
`wage_by_scarcity` fica fora até a medição da CG1 (o gargalo de bens de capital). Nesta página,
"rd1" é o perfil de 88 chaves, sem a migração.

A medição da CG1 saiu em 2026-12-22, com nove rodadas por variante sobre o rd1 de 90 chaves
(`capital-goods.pt-BR.md`, "Refeito com a poupança conservada"). O salário sozinho é misto: melhora o
posto dos países e piora o erro ponderado. Com ele, a China tem guerra civil em 1960 em 15 de 18 rodadas; sem
ele, em nenhuma de 18. Recomendação, à espera do dono: segue desligado.

## O problema

Na França de 1941–46 (rd1 e trio) as obras da metrópole param: o surto de construção de 1936–40
absorve os camponeses, a regra de investimento pula a fábrica que pede mais braços do que há
ociosos (`workers > idle`) e, de 1941 em diante, todo candidato da metrópole já foi feito. O
dinheiro livre do fundo vai de 23 % a 90 %. A troca de método poupa-braço não absorve o caixa
porque o cardápio de métodos liberados acabou, não porque o salário seja baixo; o salário é uma
fatia fixa do valor adicionado (`labor_share`, 0,6–0,7 por grupo de edifício) e não responde à
falta de gente.

## A: o salário sobe com a escassez (`wage_by_scarcity`)

- **Vaga braçal** de um estado: a parte das vagas de lavrador e de operário das fábricas
  (empregos do método × níveis) que ficou sem gente empregada, de 0 a 1. O qualificado fica
  fora: a vaga dele espera a escola (a promoção lê a alfabetização), não braços, e com ele metade
  dos estados do mundo pagaria no teto (medida D abaixo).
- **Fator do salário** = 1 + 10 × vaga (valor de desenho). A fatia do salário da semana é
  `labor_share` × fator, com teto de 95 % (a fatia que já passa disso fica como está).
- O investimento e a troca de método leem o salário do mercado × o fator do estado relativo à
  média do mercado, pesada pelos braçais empregados.
- **Disputa de braços:** a fábrica nova que pede mais braços do que há ociosos pode entrar
  enquanto cada profissão que o método pede (não só a braçal) tem menos de 5 % das vagas vazias no
  estado; o preenchimento proporcional (`fill_rate`) divide as mãos entre as fábricas. Com a
  regra lendo só a vaga braçal, as fábricas novas de serviço ficavam sem escriturário e sem
  qualificado e trabalhavam meio vazias (medida U abaixo).

Sem estado novo no save: a vaga sai das fábricas e da gente de cada semana.

Limite conhecido: a vaga conta a equipe cheia de cada fábrica. Com `jobs_follow_use` ligada (fora
do rd1), a fábrica parada pela demanda dispensa gente e essas vagas contariam como falta de mãos;
juntar as duas pede que a vaga leia a equipe em uso.

## B: a migração vai para a vaga (`migration_to_vacancy`)

- **Interna** (`econ::migration::plan`): a vontade de sair, a escolha das cidades de destino e a
  vontade de ir longe são multiplicadas por 1 + 10 × vaga do estado de destino.
- **De fora** (`demography::migration`): a atração do território (renda × distância × empregos ×
  corrente) é multiplicada por 1 + 10 × vaga braçal do território. O limite de imigração da lei
  continua valendo.

Referência: 2,41 milhões de estrangeiros na França em 1926 e 2,715 milhões em 1931, uns 7 % da
população (books.openedition.org/psorbonne/50948; Cross, *Immigrant Workers in Industrial
France*).

## Medida

Perfil rd1 do `main` `133754cb` com o #612 (hoje mesclado), 2 threads, Nice 19, só build release.

### A: as chaves desligadas não mudam nada

| Rodada de 10 anos | Hash |
|---|---|
| padrão | `71d55cda` (igual) |
| rd1 | `6ee9ce46` (igual) |
| rd1 + `wage_by_scarcity` | `d01bc264` |
| rd1 + `migration_to_vacancy` | `8b65f2f4` |

As duas ligadas passam no determinismo entre threads e em salvar/carregar.

### D: a vaga estrutural é de qualificado

Vaga por estado no mundo (870 estados), rd1 sem as chaves, `bf-bench --probe` (linha
`probe-scarcity`):

| Ano | Lavrador mediana / p90 | Operário mediana / p90 | Qualificado mediana / p90 | Estados no teto, com qualificado | sem qualificado |
|---|---|---|---|---|---|
| 1930 | 0 / 6,3 % | 0 / 7,9 % | 13,6 % / 70,7 % | 365 | – |
| 1935 | 0 / 5,0 % | 0 / 5,6 % | 21,0 % / 72,5 % | 477 | – |
| 1940 | 0 / 1,3 % | 0 / 5,2 % | 21,6 % / 70,0 % | 502 | – |

"No teto" é a vaga de 4,6 % ou mais, onde a fatia de 0,65 chega a 0,95. Com as chaves ligadas e
sem o qualificado na conta, ficam no teto 75 a 85 estados de 1930 a 1950.

### C: França, 1925–1951

rd1 contra rd1 + as duas chaves (sem qualificado, com a primeira regra de disputa, que lia só a
vaga braçal). "Fundo livre" é a parte do fundo de
investimento que nenhuma obra prometeu (janeiro).

| | rd1 | + as duas |
|---|---|---|
| Fundo livre 1941 / 1944 / 1946 | 24 % / 88 % / 83 % | 12 % / 15 % / 18 % |
| Níveis de fábrica da metrópole 1950 | 26,6 mil | 33,1 mil |
| PIB 1946 / 1950 | 8,52e11 / 9,89e11 | 8,07e11 / 9,50e11 |
| Camponeses 1941 | 2,72 M | 4,23 M |
| Estrangeiros 1941 | 1,94 M | 2,17 M |

As obras da metrópole não param mais na guerra, mas o PIB fica 4–5 % abaixo. Com o qualificado na
conta o fundo também enchia de obras e o PIB de 1950 ficava 13 % abaixo. Os estrangeiros de 1931
(cerca de 1,2 milhão) ficam abaixo da referência de 2,7 milhões com e sem as chaves.

### E: custo

27 anos com as duas chaves: 97 s de CPU, contra 124 s sem elas. Não pesam.

### U: ocupação e venda por nível de fábrica

Sonda descartável, 1925–1976, fábricas privadas, média pesada por nível. "Ocupação" é a parte dos
empregos preenchida; "utilização" é a parte da capacidade que a venda pede; "efetivo" é ocupação
× insumos × utilização.

| 1975 | Níveis | Ocupação | Utilização | Efetivo |
|---|---|---|---|---|
| Mundo, rd1 | 1,280 M | 0,956 | 0,862 | 0,821 |
| Mundo, + salário (disputa pela vaga braçal) | 1,296 M | 0,912 | 0,859 | 0,779 |
| Mundo, + salário (disputa por profissão) | 1,255 M | 0,958 | 0,863 | 0,824 |
| França, rd1 | 33,1 mil | 0,931 | 0,858 | 0,797 |
| França, + salário (disputa pela vaga braçal) | 42,6 mil | 0,714 | 0,847 | 0,585 |
| França, + salário (disputa por profissão) | 33,1 mil | 0,935 | 0,880 | 0,820 |

A utilização quase não muda: a queda do PIB com a primeira regra não vinha da venda. Vinha da
ocupação, porque o PIB do jogo é a produção vendida × a ocupação. Os níveis a mais eram quase
todos de serviço que pede escriturário: em 1975, `trade_center` tinha +30,8 mil níveis, com
ocupação de 0,92 a 0,84, e `bank` +5,3 mil, de 0,88 a 0,80. Com a disputa por profissão a
ocupação volta.

### B: 101 anos

Com a disputa por profissão:

| | rd1 | + salário | + migração | as duas |
|---|---|---|---|---|
| Hash de 101 anos | `048e77ea` | `456fb11f` | `cb5444ad` | `e479b616` |
| PIB mundial 1945 / 1975 / 2022 / 2025 (tri) | 12,3 / 36,4 / 113,4 / 118,4 | 12,0 / 35,3 / 110,8 / 116,3 | 12,4 / 37,0 / 116,1 / 119,9 | 12,1 / 35,9 / 110,3 / 116,8 |
| Erro log. pop 2025 / PIB 2022 / PIB pc 2022 | 0,54 / 0,89 / 0,72 | 0,52 / 0,86 / 0,68 | 0,53 / 0,89 / 0,71 | 0,52 / 0,86 / 0,68 |
| Correlação de posto do PIB pc 2022 | 0,61 | 0,63 | 0,60 | 0,63 |
| Independências / ainda colônia | 62 / 26 | 66 / 20 | 61 / 26 | 65 / 21 |

Com a primeira regra (disputa pela vaga braçal) o salário dava 107,7 tri em 2022 e as duas
juntas 105,2 tri, com 77 independências e 9 ainda colônia.

O PIB real de 2022 é 133,4 tri. A migração para a vaga sozinha não tem melhora nem piora
provada (PIB mundial +2 % em 2022 e +1 % em 2025, uma trajetória só). O salário pela escassez fica
3 % abaixo em 1975 e 2 % abaixo em 2022. O erro do PIB por país cai de 0,89 para 0,86, mas é média
simples de 87 unidades e a queda é quase toda da Islândia (71 mil habitantes): sem ela, vai de
0,831 para 0,824. Nas unidades com 5 milhões de habitantes ou mais, o erro é 0,739 no rd1, 0,742
com o salário e 0,761 com a migração (só a Libéria soma 0,034 nesta). Na França o salário baixa o PIB de
1990–2010 (2000: 5,7e12 contra 9,3e12) e em 2020 ainda fica 17 % abaixo.

**A França depois de 1965 não vale como leitura** (achado de 2026-12-22, nas rodadas do rd1). Quando
um grupo da população muda de tamanho, a poupança dele é multiplicada pelo tamanho novo sobre o
antigo (`econ::monthly`, na aplicação do trabalho do mês). Na dispensa dos convocados isso cria
dinheiro: 51 % do PIB francês em 1965, 112 % em 1975 e 181 % em 1985. Os números de 1990–2010 desta
página ficam só como registro, e a comparação se refaz depois do conserto.

### Perguntas em aberto

- Por que a França com o salário pela escassez cai em 1990–2010 (com as duas chaves: 2000 com
  6,0e12, contra 9,3e12 no rd1).
- O PIB da França de 1941 fica abaixo do rd1 com o salário (6,48e11 contra 7,03e11) antes de
  qualquer disputa por gente.
- Os estrangeiros na França de 1931 ficam abaixo da referência com e sem as chaves (fila de
  calibração).
