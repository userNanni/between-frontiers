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

## Os níveis que o arredondamento perdia (FR1): `first_levels_by_remainder` (desligada)

Na partida, a conta de 1925 dá a cada país uma fração de nível de cada fábrica, e cada país arredonda a sua. Um bem que
quase todos pedem em fração pequena some: no perfil `rd1`, o mundo pede 5,58 fábricas de adubo e nasce uma; com as chaves de
fazenda da GT1, GT2 e GT5, pede 3,59 e não nasce nenhuma.

**A regra.** Vale só para a fábrica de bem comerciável, que não seja mina, fazenda nem bem local, e só quando os níveis
arredondados ficam abaixo de **metade** do que o mundo pede. A soma do mundo é então arredondada e repartida pelas maiores
frações; o empate vai para a primeira tag em ordem alfabética, a metrópole antes das colônias. As outras fábricas não mudam.

- **A metade é valor de desenho, sem fonte.** Ela separa o adubo do resto: o segundo pior caso medido, a fundição de metais
  comuns, fica entre 79 e 86 %.
- **O mapa do adubo não fica certo.** Pela maior fração, as fábricas vão para China, Reino Unido, Índia e Japão, e Alemanha e Estados
  Unidos, que faziam adubo em 1925, ficam sem nenhuma. A regra não corrige isso com o lugar histórico: a fração vem da
  procura, e no jogo ela é só a das fábricas de explosivos, porque toda fazenda começa sem adubo.
- **Depois disso ainda há um corte.** O estado com mais postos do que gente perde níveis de toda fábrica, arredondados para
  baixo, e uma fábrica de um nível só pode sumir ali.
- Muda o mapa de 1925 e só vale para partida nova. Não há campo de save.

**Medida** (2026-12-23): perfil `rd1` com `farm_wage_picks_method`, `farm_by_land`, `farm_levels_put_back` e
`hand_farms_last`, sem e com esta chave, 3 pares de 7 anos. Com três pares, nenhuma diferença do placar pode passar do ruído.

| | sem a chave | com a chave | faixa escrita antes |
|---|---|---|---|
| fábricas de adubo na abertura (o mundo pede 3,59) | 0 | 4 | ao menos metade do pedido |
| maior fila de obras de fábrica de adubo em 1925 | 683 a 684 | 176 | até 68: a fila não se forma; 69 a 342: em parte |
| preço do adubo, média de 1925 (1 = preço-base) | 2,36 a 2,37 | 0,98 | 0,67 a 1,5 |
| preço do adubo, média de 1926 | 0,94 a 0,95 | 1,00 | 0,67 a 1,5 |
| PIB do mundo em 1930 | — | −0,3 a +0,1 % | só relatado |

A falta de adubo de 1925 acaba. A fila de obras cai a um quarto, mas não some: a hipótese de que ela vinha só da falta de
fábrica na abertura se confirma em parte, e o resto não foi estudado. O preço é a média dos países que compram adubo.
Desligada, a chave não muda nada: os hashes de 10 anos e o de 101 anos do `rd1` são iguais aos do `main`.

## A escola das mães: `mothers_schooling_step` (desligada)

A escola das mães segue a alfabetização das mulheres do estado com 240 meses de atraso: a cada mês, 1/240 da
distância. As contas têm três casas, e 1/240 de menos de 0,12 arredonda para zero: a escola só anda quando está 0,12
atrás, e nunca chega mais perto. Ela entra nos filhos por mulher e na mortalidade.

Enquanto a alfabetização sobe depressa, isso quase não aparece, porque o atraso exato de 240 meses também deixa a escola
perto de 0,12 atrás. Aparece no começo e no fim da subida. No `rd1`, medido: a escola da China fica em 0,131 de 1925 a
1945, com a alfabetização de 0,21 a 0,33; a dos Estados Unidos fica em 0,926 por cem anos, com o alvo em 0,98.

Com a chave, a parte da distância que não dá um milésimo inteiro diz em quantos dos 240 meses se anda um milésimo a mais,
e esses meses ficam espalhados (`schooling_step`). A conta fica a menos de 0,005 da exata, nos dois sentidos, sem campo
novo no save. Com o ensino por coorte ligado (`schooling`), a escola das mães vem das coortes e a chave não faz nada.

Medido no `rd1`, quatro pares de 101 anos: a escola fica a até 0,011 da conta exata nos seis países conferidos, e a
população do mundo sobe 0,24 % em 1950 e 1,47 % em 2025, mais longe da história (em 2023, de 6,4 para 8,1 % acima). O
limite escrito antes era uma queda de 0 a 3 % em 2025, e reprovou: a previsão errava os filhos por mulher.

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
