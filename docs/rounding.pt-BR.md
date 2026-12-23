# Arredondamento: as sobras guardadas

O jogo guarda produtividade com três casas decimais e gente em pessoas inteiras. Uma regra que soma
pouco de cada vez perde a parte que não cabe. Duas chaves, as duas desligadas,
guardam essa parte no save (`GameWorld::remainders`, versão 90) e somam na vez seguinte.

| Chave | O que guarda | Sem ela |
|---|---|---|
| `carry_tfp_rest` | o que não coube na produtividade de cada estado no 1º de janeiro | o avanço do ano menor que 0,0005 some, e cada fator da conta é arredondado a 0,001 |
| `carry_vital_rest` | a fração de nascimento e a fração de morte, todo mês | a fração é jogada fora: num lugar pequeno quase ninguém morre em cada faixa |

**Produtividade.** Com a chave, a conta do ano é feita com nove casas, sobre o valor guardado mais a
sobra. O valor na tela continua com três casas e fica sempre a menos de 0,0005 da conta exata. Em 50
anos sem a chave, o estado que mais erra fica a 0,035 da conta exata (teste
`fifty_years_meet_the_exact_account`, só com a regra anual rodando).

**Nascimentos e mortes.** São 17 faixas de idade por estado, e em cada uma se perde meia morte por
mês em média. Os nascimentos entram na mesma chave porque perdem também, para o outro lado: corrigir
só as mortes deixaria o lugar pequeno com gente de menos. No teste, um lugar de 5.000 pessoas cresce
31 % a mais que um país de 50 milhões com as mesmas taxas em 50 anos; com a chave, 2,6 % a mais.

O save guarda dois números por estado, um de nascimento e um de morte: dentro do mês, a fração de uma
faixa de idade passa para a seguinte, e só a da última espera o mês que vem. Guardar um número por
faixa dá a mesma gente e as mesmas idades e aumenta o save em 2 %.

**O que continua arredondado.** O envelhecimento passa 1/60 de cada faixa por mês para a seguinte, e
a fração fica na faixa mais nova. Ninguém some, mas o lugar pequeno envelhece mais devagar: é a causa
dos 2,6 % (com essa fração guardada também, seriam 0,2 %; conta à parte, fora do jogo).

## Medido

Perfil `rd1`, 60 anos, cinco pares de rodadas com a mesma semente; critério escrito antes. Diferença
contra a base, média dos cinco pares (renda e população em %, alfabetização em pontos).

| | mundo 1950 | mundo 1975 | mediana 1975 | quem mais pesa em 1975 | Brasil | China | Índia | Turquia |
|---|---|---|---|---|---|---|---|---|
| `carry_tfp_rest`: renda por pessoa | +0,19 | +0,40 | −0,01 | URSS (+1,5) | +0,8 | +0,2 | 0,0 | +0,1 |
| alfabetização | +0,02 | +0,05 | 0,00 | China (0,0) | +0,1 | 0,0 | +0,1 | 0,0 |
| população | 0,00 | −0,02 | +0,08 | Índia (−0,1) | −0,1 | −0,1 | −0,1 | +0,3 |
| `carry_vital_rest`: renda por pessoa | +0,02 | +0,09 | +0,20 | URSS (+1,7) | −1,6 | −0,2 | −0,2 | −0,2 |
| alfabetização | 0,00 | +0,02 | 0,00 | URSS (+0,3) | +0,1 | 0,0 | 0,0 | +0,1 |
| população | −0,07 | −0,11 | −0,26 | URSS (−0,3) | −0,1 | +0,1 | 0,0 | −0,2 |

- **`carry_tfp_rest` quase não muda o jogo.** A produtividade guardada fica 0,2 % maior no mundo e
  0,5 % na China em 1950 (uma rodada). A diferença de PIB não passa do ruído entre sementes.
- **`carry_vital_rest` resolve o lugar pequeno e não mexe no resto.** Em 1975 há 27 % de gente a
  menos em Andorra, 20 % em Liechtenstein, 17 % em São Marino, 15 % na Groenlândia e 13 % no Catar.
  Nenhum país de mais de 10 milhões muda mais de 1 %.
- **Custo.** O save de 1934 cresce 0,3 % com `carry_vital_rest` (6 kB). O tempo da demografia não
  muda acima do ruído da medida (cinco rodadas de 10 anos por braço, que variam até 25 %).

**Save e tela.** Save da versão 89 ou anterior abre com sobra zero. Nenhuma tela muda: as sobras são
menores que o último algarismo mostrado.
