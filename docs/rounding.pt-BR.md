# Arredondamento: a sobra de nascimentos e mortes, e o que continua arredondado

O jogo guarda gente em pessoas inteiras e produtividade com três casas decimais. Uma regra que soma pouco de cada vez
perde a parte que não cabe. Uma dessas perdas tem conserto atrás de uma chave; as outras são conhecidas e ficam como
estão.

## Nascimentos e mortes: `carry_vital_rest` (desligada)

A demografia roda todo mês em 17 faixas de idade por estado, e em cada uma se perde meia morte em média. Num lugar
pequeno quase ninguém morre. Com a chave, a fração de nascimento e a de morte ficam no save
(`GameWorld::remainders`, versão 90) e somam no mês seguinte.

- **Nascimentos entram na mesma chave** porque perdem também, para o outro lado: corrigir só as mortes deixaria o
  lugar pequeno com gente de menos.
- **Dois números por estado**, um de nascimento e um de morte. Dentro do mês, a fração de uma faixa passa para a
  seguinte, e só a da última espera o mês que vem. Um número por faixa dá a mesma gente e as mesmas idades e aumenta
  o save em 2 %.
- **No teste**, um lugar de 5.000 pessoas cresce 31 % a mais que um país de 50 milhões com as mesmas taxas em 50 anos.
  Com a chave, 2,6 % a mais.

### Medido

Perfil `rd1`, 60 anos, cinco pares de rodadas com a mesma semente; critério escrito antes. Diferença contra a base,
média dos cinco pares (renda e população em %, alfabetização em pontos).

| | mundo 1950 | mundo 1975 | mediana 1975 | quem mais pesa em 1975 | Brasil | China | Índia | Turquia |
|---|---|---|---|---|---|---|---|---|
| população | −0,07 | −0,11 | −0,26 | URSS (−0,3) | −0,1 | +0,1 | 0,0 | −0,2 |
| renda por pessoa | +0,02 | +0,09 | +0,20 | URSS (+1,7) | −1,6 | −0,2 | −0,2 | −0,2 |
| alfabetização | 0,00 | +0,02 | 0,00 | URSS (+0,3) | +0,1 | 0,0 | 0,0 | +0,1 |

- **Resolve o lugar pequeno.** Em 1975 há 27 % de gente a menos em Andorra, 20 % em Liechtenstein, 17 % em São Marino,
  15 % na Groenlândia e 13 % no Catar. Nenhum país de mais de 10 milhões muda mais de 1 %.
- **Brasil e URSS em 1975 estão dentro do acaso.** Brasil −1,6 %, intervalo de 95 % de −4,8 a +1,5 (t = −1,4); URSS
  +1,7 %, de −0,9 a +4,3 (t = 1,8). Só com outra semente, sem a chave, os dois já variam 1,8 a 1,9 % (desvio-padrão).
- **Custo.** O save de 1934 cresce 0,3 % (6 kB). O tempo da demografia não muda acima do ruído da medida (cinco
  rodadas de 10 anos por braço, que variam até 25 %).

Save da versão 89 ou anterior abre com sobra zero. Nenhuma tela muda.

## O que continua arredondado

Conhecido e não corrigido. **Medido** é de rodada; **conta** é cálculo à parte.

| Onde | O que se perde | Tamanho |
|---|---|---|
| Produtividade do país, no 1º de janeiro (`econ/yearly.rs`) | o avanço do ano menor que 0,0005 | medido: 0,33 % da produtividade do mundo em 1950 e 0,11 % em 1975; em 1950, China 0,54, Índia 0,36, Brasil 0,20, Turquia 0,19 |
| Envelhecimento (`demography/mod.rs`), 1/60 de cada faixa por mês | ninguém some, mas o lugar pequeno envelhece mais devagar | conta: é a causa dos 2,6 % acima; com essa fração guardada também, 0,2 % |
| Ida do campo para a cidade | a fração de pessoa | medido: 0,02 % no mundo |
| Pesquisa | a fração do ponto do mês | medido: até 0,3 % |

A produtividade teve conserto escrito e medido, e ele saiu: a renda por pessoa do mundo mudou +0,2 % em 1950 e +0,4 %
em 1975, dentro do ruído entre sementes, e isso não paga uma chave e um campo no save.
