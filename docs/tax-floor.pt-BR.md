# O imposto que baixa e não volta (ES1)

Diz quantos países terminam abaixo da carga histórica de impostos, quanto isso pesa, por que
acontece com os Estados Unidos, e o que a opção C precisa ter. Nasceu de `docs/land-people.pt-BR.md`, seção 5.

## 1. A regra de hoje

Em janeiro, `yearly_taxes` (`crates/bf-sim/src/econ/public.rs`) corrige a carga histórica do país por um fator que
começa em 1,00, com piso de 0,60 e teto de 2,20:

- **sobe** 0,10 se o juro passa de 25 % da receita ou o caixa fica negativo, e 0,05 se o juro passa de 12 %;
- **desce** 0,05 se o juro é menor que 4 % da receita, a dívida é menor que 40 % do PIB e o caixa passa de 37,5 %
  da receita de um ano (quatro meses e meio).

Depois que o caixa volta ao normal, nada leva o fator de volta a 1,00.

## 2. Quantos países, e quanto pesa

Fator lido em junho de cada ano, país a país, no perfil `rd1` com `schools_on_account`. **É uma semente só.** A
rodada de 60 anos repetiu a hash da rodada guardada. A de 101 anos dá os mesmos números até 1984.

"Perdido" é conta nossa sobre o fator lido: o imposto que o mesmo PIB daria com o fator em 1,00, menos o cobrado.
Não conta o que o imposto maior mudaria na economia. "Mediana" é a perda do país do meio, em % do PIB dele.

**Rodada de 60 anos**

| Ano | Países abaixo | Parte do PIB mundial | Perdido, % do PIB mundial | Mediana | Quem mais pesa no perdido |
|---|---:|---:|---:|---:|---|
| 1950 | 17 de 105 | 0,5 % | 0,02 | 0 | Nova Zelândia 59 % |
| 1965 | 51 de 127 | 5,4 % | 0,14 | 0 | Tchecoslováquia 19 %, Canadá 16 %, Austrália 12 % |
| 1984 | 59 de 140 | 5,5 % | 0,26 | 0 | Tchecoslováquia 15 %, Suíça 12 %, Canadá 11 %, Suécia 11 % |

**Rodada de 101 anos**

| Ano | Países abaixo | Parte do PIB mundial | Perdido, % do PIB mundial | Mediana | Quem mais pesa no perdido |
|---|---:|---:|---:|---:|---|
| 2000 | 65 de 141 | 27,4 % | 2,16 | 0 | Estados Unidos 70 %, Alemanha 16 % |
| 2010 | 84 de 141 | 39,3 % | 2,73 | 2,7 % | Estados Unidos 52 %, Reino Unido 12 %, Alemanha 11 % |
| 2025 | 113 de 141 | 72,4 % | 6,40 | 7,2 % | União Soviética 27 %, Estados Unidos 23 %, Reino Unido 9 %, França 7 % |

- Até 1984 é um problema de países pequenos e médios (o maior é o Canadá). Depois chega às maiores economias.
- Dos 115 países que algum dia ficaram abaixo da carga histórica, só 5 subiram depois do ponto mais baixo: Letônia,
  Estônia, Tuva, Brunei e Catar.
- **Sem leitura:** Angola, Benin, Burkina Faso, Guiné, Mali, Moçambique, Mauritânia, Níger e Chade. Eram colônias em
  1925, viram países no meio da rodada, e a sonda não os lia. Ficam fora das duas tabelas.

## 3. Por que os Estados Unidos chegam ao piso

Média dos doze meses do ano, em % da receita, na rodada de 101 anos. O caixa é sobre a receita de um ano.

| Ano | Compras do Estado | Juro | Saldo | Caixa | Fator |
|---|---:|---:|---:|---:|---:|
| 1970 | 89,9 | 2,6 | +0,2 | 24,7 | 1,00 |
| 1976 | 92,0 | 2,6 | −2,1 | 34,3 | 1,00 |
| 1980 | 90,9 | 1,8 | +0,7 | 32,6 | 1,00 |
| 1984 | 89,2 | 1,9 | +2,3 | 38,1 | 1,00 |
| 1986 | 82,2 | 1,9 | +8,7 | 40,1 | 0,90 |
| 1988 | 90,6 | 2,3 | −1,4 | 46,1 | 0,80 |
| 1992 | 92,1 | 2,8 | −6,5 | 38,3 | 0,60 |
| 1996 | 91,3 | 3,2 | −6,2 | 24,9 | 0,60 |
| 2000 | 91,9 | 4,3 | −7,9 | 25,0 | 0,60 |

1. **Não foi receita acima da história.** O fator ficou em 1,00 até 1984.
2. **O gasto ficou um pouco atrás da receita.** As compras do Estado caíram de 92 % para 89 % da receita entre 1976 e
   1984, e o caixa passou da linha de 37,5 %. Não separamos por que as compras ficaram atrás.
3. **O corte se sustenta sozinho.** A linha compara o caixa com a receita, e cada corte diminui a receita. Em 1992 o
   caixa ainda passava da linha, já com déficit de 6,5 % da receita.
4. **Nada traz o imposto de volta.** De 1994 a 2000 o caixa está no nível de reserva e o déficit fica entre 6 % e
   8 % da receita. O fator só subiria com o juro acima de 12 % da receita, e ele está perto de 4 %.

A Alemanha chega ao piso no mesmo ano. O fator dela sobe a 1,20 em 1929, começa a cair em 1981 e fica abaixo de 1,00 a partir de
1985, com o caixa entre 46 % e 52 % da receita de 1982 a 1990.

## 4. O desenho da opção C

As opções estão em `docs/land-people.pt-BR.md`, seção 6. A recomendada é a C, em chave própria, desligada até medir.
Ela tem duas partes:

- **a volta:** quando o caixa deixa de sobrar, o fator sobe 0,05 por ano até 1,00. Cobre os Estados Unidos de 1994 a
  2000;
- **o gatilho do corte:** comparar o caixa com o PIB ou com o gasto do Estado, e não com a receita. Assim o corte
  não puxa o corte seguinte.

**Nada disto foi medido.** Se a opção for aprovada, a medida compara a C com o gatilho de hoje e a C com o gatilho
novo, contra a regra atual, com mais de uma semente, e mostra o total, a mediana e o país que mais pesa.

## 5. A regra: `taxes_climb_back` (desligada)

O dono escolheu a C em 2026-12-23. Com a chave ligada, `yearly_taxes` muda em dois pontos, só para quem está
abaixo da carga histórica:

- **o gatilho do corte** compara o caixa com a receita que as alíquotas históricas dariam nesse ano (a receita
  dividida pelo fator). Essa medida acompanha o PIB e não encolhe com o corte. A linha continua em 37,5 %;
- **a volta:** quando o caixa cai ao nível da reserva (13 semanas, 25 % dessa mesma receita), o fator sobe 0,05 por ano
  até 1,00. Entre as duas linhas nada muda, para o imposto não subir e descer a cada ano.

Não há constante nova nem campo novo no save. O juro caro e o caixa negativo continuam subindo o imposto como antes.

**Na tela.** O painel do orçamento já mostra a correção fiscal da regra ("× 0,80"), que é o fator.
