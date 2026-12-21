# Escassez de mãos (EW1)

Decisão do dono de 2026-12-21: EW1 = A + B, as duas como chaves desligadas e neutras, medidas
no perfil rd1 antes de entrar nele. O destino da poupança ociosa fica para a calibração.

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
  enquanto a vaga do estado fica abaixo de 5 %; o preenchimento proporcional (`fill_rate`) divide
  as mãos entre as fábricas.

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

rd1 contra rd1 + as duas chaves (sem qualificado). "Fundo livre" é a parte do fundo de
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

### B: 101 anos

| | rd1 | + salário | + migração | as duas |
|---|---|---|---|---|
| Hash de 101 anos | `048e77ea` | `250dc5ed` | `cb5444ad` | `14a3d4ec` |
| PIB mundial 1945 / 1975 / 2025 (tri) | 12,3 / 36,4 / 113,4 | 11,7 / 33,4 / 107,7 | 12,4 / 37,0 / 116,1 | 11,9 / 34,3 / 105,2 |
| Erro log. pop / PIB / PIB pc 2025 | 0,54 / 0,89 / 0,72 | 0,51 / 0,89 / 0,70 | 0,53 / 0,89 / 0,71 | 0,52 / 0,87 / 0,67 |
| Correlação de posto 2025 | 0,61 | 0,58 | 0,60 | 0,62 |
| Independências / ainda colônia | 62 / 26 | 68 / 16 | 61 / 26 | 77 / 9 |
| Níveis de fábrica no mundo 2024 | 2,93 M | 3,07 M | 2,97 M | 3,02 M |

O PIB real de 2022 é 133,4 tri. A migração para a vaga sozinha é quase neutra (PIB +2 %). O
salário pela escassez baixa o PIB (−8 % em 1975, −5 % em 2025) com 3–5 % mais níveis de fábrica.
Na França, o salário sozinho dá 2,07e12 em 1975 contra 2,83e12, e as duas juntas param de crescer
de 1995 a 2025.

O PIB do jogo é o valor adicionado a preço-base do que foi vendido (`econ::week`), e a vaga de
operário fica em 0–1 %. Então a queda vem de menos venda por nível, não de falta de gente. Por
que o salário mais alto leva a fábricas que vendem menos fica em aberto, e por isso nenhuma das
duas chaves entra no perfil rd1 por enquanto.

### Perguntas em aberto

- Por que o salário pela escassez dá mais níveis de fábrica e menos venda (PIB) no mundo: a
  próxima medida é a utilização e a venda por nível, rd1 contra rd1 + salário.
- Por que a França com as duas chaves para de crescer de 1995 a 2025 (PIB perto de 5,2e12,
  níveis de 119 mil a 107 mil, contra 1,4e13 no rd1).
- Por que as duas juntas mudam as independências (77 e 9 ainda colônia, contra 62 e 26).
- Os estrangeiros na França de 1931 ficam abaixo da referência com e sem as chaves (fila de
  calibração).
