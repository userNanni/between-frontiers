# Arredondamento: as sobras guardadas

O jogo guarda produtividade com três casas decimais e gente em pessoas inteiras. Uma regra que soma
pouco de cada vez perde a parte que não cabe, sempre do mesmo lado. Duas chaves, as duas desligadas,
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

**Save e tela.** Save da versão 89 ou anterior abre com sobra zero. Nenhuma tela muda: as sobras são
menores que o último algarismo mostrado.
