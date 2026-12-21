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

- **Vaga braçal** de um estado: a parte das vagas de lavrador, operário e qualificado das
  fábricas (empregos do método × níveis) que ficou sem gente empregada, de 0 a 1.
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

A preencher: rd1 contra rd1 + as duas chaves, 101 anos; França 1941–46 (obras da metrópole,
caixa ocioso, PIB) com e sem.
