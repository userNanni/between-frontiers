# A renda do camponês depois de 1929 (estudo, 2026-12-22)

Pergunta: por que a renda real do camponês em 1950 fica entre 8 e 35 (1929 = 100) nos oito países lidos?
Nenhuma regra nem dado mudou.

**Resposta curta.** Nos países ricos a queda é real e vem da troca de método: quem perde a vaga para a
máquina continua contado como camponês e fica quase sem dinheiro. Nos países pobres, boa parte é defeito de
medida: a comida que a família planta para si não conta como renda. O preço da colheita quase não pesa. O que
está errado contra a história é o ritmo da máquina.

**Como foi medido.** Perfil `rd1` com 94 chaves, 1925 a 1950, três repetições por caso; mediana lida em julho.
O segundo caso, "fazenda presa", é uma sonda de estudo: nenhuma fazenda à mão pode trocar de método. As linhas
marcadas *conta* são cálculo sobre a medida.

## 1. É a troca de método

| Renda real em dinheiro por camponês, 1929 = 100 | com troca: 1935 | 1940 | 1950 | fazenda presa: 1950 |
|---|---:|---:|---:|---:|
| EUA | 16 | 11 | 14 | 122 |
| Alemanha | 8 | 8 | 19 | 189 |
| França | 61 | 53 | 19 | 232 |
| Itália | 20 | 6 | 10 | 130 |
| Japão | 34 | 9 | 8 | 161 |
| Índia britânica | 33 | 33 | 35 | 126 |
| China | 33 | 32 | 34 | 131 |
| Brasil | 86 | 84 | 35 | 149 |

As repetições ficam perto da mediana. As exceções são os EUA (16 a 34) e o Japão (18 a 42) em 1935 e o
Brasil em 1950 (27 a 37).

## 2. Quem tem fazenda e quem não tem

"Com fazenda" é a gente que vive de um lugar de camponês numa fazenda à mão. "Roça própria" é o resto, que
planta para comer e vende a sobra. Milhões de pessoas, com a troca ligada:

| | com fazenda: 1929 | 1935 | 1940 | 1950 | roça própria: 1929 | 1935 | 1940 | 1950 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| EUA | 8,8 | 1,5 | 0,7 | 0,5 | 26,1 | 25,3 | 22,5 | 21,7 |
| Alemanha | 3,4 | 0,0 | 0,0 | 0,0 | 10,1 | 8,5 | 6,6 | 4,8 |
| França | 9,1 | 5,8 | 4,6 | 0,1 | 45,5 | 46,1 | 45,8 | 43,1 |
| Itália | 5,3 | 0,9 | 0,1 | 0,1 | 7,7 | 9,4 | 9,4 | 9,9 |
| Japão | 8,4 | 2,9 | 0,3 | 0,0 | 26,8 | 27,5 | 23,8 | 20,7 |
| Índia britânica | 29,3 | 5,0 | 3,5 | 0,0 | 195,2 | 215,4 | 227,7 | 257,5 |
| China | 36,3 | 9,4 | 6,4 | 0,0 | 297,5 | 336,3 | 359,4 | 417,9 |
| Brasil | 2,5 | 2,2 | 2,1 | 0,5 | 16,3 | 17,0 | 17,2 | 18,5 |

Renda real em dinheiro por pessoa e por semana, a preços de 1925. "Comida" é *conta*: o valor do que se
planta para comer, dividido entre quem está sem emprego.

| | com fazenda: 1929 | 1940 | roça própria: 1929 | 1940 | 1950 | comida: 1929 | 1950 |
|---|---:|---:|---:|---:|---:|---:|---:|
| EUA | 59,5 | 25,2 | 0,49 | 1,06 | 1,87 | 3,13 | 4,32 |
| Alemanha | 27,8 | – | 0,36 | 0,60 | 1,46 | 2,30 | 3,52 |
| França | 31,5 | 24,8 | 0,50 | 0,80 | 1,08 | 3,13 | 3,95 |
| Itália | 33,9 | 13,8 | 0,50 | 0,76 | 1,40 | 3,11 | 4,45 |
| Japão | 30,4 | 20,0 | 0,30 | 0,44 | 0,61 | 1,83 | 2,43 |
| Índia britânica | 16,2 | 14,6 | 0,48 | 0,62 | 0,91 | 3,02 | 3,64 |
| China | 16,0 | 15,7 | 0,33 | 0,43 | 0,74 | 2,09 | 2,57 |
| Brasil | 19,8 | 21,0 | 0,26 | 0,25 | 0,38 | 1,59 | 1,71 |

- Quem perde a fazenda passa a ter em dinheiro cerca de 1 a 3 % do que tinha.
- **Já em 1929 a maioria dos camponeses estava na roça própria**, de 59 % (Itália) a 89 % (China).

## 3. O defeito de medida

- **Comida própria fora da renda.** Somada (*conta*), o índice de 1950 sobe para 89 na Índia, 83 na China,
  64 no Brasil e 63 na França. Fica em 55 na Alemanha, 38 na Itália, 37 nos EUA e 35 no Japão.
- **Deflator:** não é a causa. O nível de preços é o mesmo do país, e os dois casos usam a mesma régua.
- **Mudança de quem entra na conta:** é a causa da média cair, e é gente de verdade: quem ficou sem lugar.
- **A regra da perda de sustento** (`econ::livelihood`, chave da DEP1) lê a mesma renda em dinheiro, sem a
  comida. Exagera a perda no país pobre: na Índia e na China, de três a quatro vezes (seção 9).

## 4. Quem continua plantando

Quase toda a queda da média até 1950 é gente que saiu da fazenda (*conta*): 100 % ou mais na Índia, na China,
na Alemanha, na França, no Japão e no Brasil. Nos EUA e na Itália são uns 67 %; o resto é queda de quem ficou.

| Fazenda à mão nos EUA, por pessoa e semana | 1929 | 1935 | 1940 |
|---|---:|---:|---:|
| Volume vendido, a preço de base | 113,6 | 69,6 | 39,8 |
| Valor que sobra dos insumos, por unidade vendida | 0,92 | 0,98 | 1,09 |
| Parte paga ao camponês | 57 % | 58 % | 58 % |

- **Preço:** não cai; o do trigo fica em 0,98 do preço de base.
- **Divisão:** a parte do camponês não muda.
- **Volume:** é a queda toda. Com a fazenda presa o volume não cai (118,6 em 1929, 135,1 em 1940). Se a causa é
  venda perdida para a fazenda com máquina, ou são só os estados fracos que sobraram à mão, não foi separado.

## 5. Para onde foi o dinheiro

Com troca contra fazenda presa, no mesmo ano de 1950, milhões por semana a preços de 1925:

| | EUA: com troca | presa | Índia: com troca | presa | China: com troca | presa |
|---|---:|---:|---:|---:|---:|---:|
| Camponês, da fazenda | 9 | 633 | 0 | 872 | 0 | 1 041 |
| Assalariado rural | 570 | 180 | 713 | 167 | 834 | 237 |
| Pessoal técnico e outros | 2 935 | 2 457 | 587 | 411 | 659 | 598 |
| Dono da terra | 1 177 | 1 086 | 606 | 656 | 699 | 843 |
| Máquina, combustível, adubo e ferramenta | 197 | 186 | 86 | 80 | 113 | 131 |
| Volume da colheita vendida | 5 184 | 4 801 | 2 027 | 2 221 | 2 385 | 2 884 |

- **Vai para o assalariado rural e o técnico**, que são menos gente. Dos três, o dono da terra só ganha
  nos EUA.
- **A fábrica de trator não ganha quase nada:** a máquina custa pouco demais na tabela.
- **O comprador não ganha comida mais barata:** o preço não cai, e na Índia e na China vende-se menos.
- **O mercado interno não encolhe em dinheiro.** A renda somada de todos em 1950 é maior com a troca:
  15 % na Itália, 10 % nos EUA e na França, 9 % no Japão, 8 % na Alemanha, 4 % na Índia e 3 % na China; no Brasil é
  1 % menor. Portanto este achado, sozinho, não explica o atraso dos países pobres.
- **A mesa do camponês piora.** Necessidades básicas atendidas em 1950, com troca e com a fazenda presa:
  EUA 0,72 e 0,90; Índia 0,72 e 0,97; China 0,61 e 0,86; Alemanha 0,32 e 0,89; Japão 0,30 e 0,88.

## 6. O trator na vida real

| Parte da força de tração que vinha do animal | 1930 | 1948/49 |
|---|---:|---:|
| Mundo | 96,5 % | 86,3 % |
| América do Norte | 73,4 % | 32,8 % |
| Europa, sem Reino Unido e URSS | 95,4 % | 85,6 % |
| América Latina | 99,7 % | 99,1 % |
| Extremo Oriente | ~100 % | 99,9 % |
| África | 99,3 % | 98,3 % |

Fonte: Collins (2010), tab. 1, um rascunho de congresso. A tabela dele traz 89,5 % para o Extremo Oriente em
1930, mas sem nenhum trator na linha; "~100 %" é correção minha.

A FAO conta, em milhares de tratores, 1939 e 1950: Ásia 8 e 31; América Latina 35 e 90; África 17 e 63; Europa
sem o Leste e a URSS 223 e 747 (FAO, 1952, tab. 16 e 66).

No jogo, as fazendas à mão no mundo caem de 72 % (1930) para 24 % (1940) e 4 % (1950); na Índia e na China
chegam a zero. As medidas não são iguais (fazenda contra força de tração), mas a ordem é outra: a Ásia de 1950
quase não tinha trator.

## 7. Os 30 % de colheita a mais

O número entrou no catálogo original (#23) sem fonte. O estudo da lavoura (`trades-1925.pt-BR.md`, seção 7) já
não achou efeito provado do trator sozinho na colheita. O degrau 2 da TR1 vai medir em separado: só o custo
corrigido, só a colheita corrigida e os dois juntos.

## 8. O que fazer

1. **Não criar regra para a renda.** Consertar o ritmo da máquina, no degrau 2.
2. **Contar a comida própria** quando a tela ou uma regra falar da renda do camponês. É mudança de medida, em
   chave própria (RC1, aprovada pelo dono em 2026-12-23; seção 9).
3. **Perguntar ao estudo dos países pobres** por que tanta gente está na roça própria já em 1925, e não só
   depois.

## 9. A comida própria conta (RC1)

Chave `own_food_is_income`, desligada. A comida que a família planta e come passa a valer como renda em dois lugares:

- **na tela do estado**: a renda por pessoa soma a comida, e a nota embaixo diz quanto dela é comida própria;
- **na regra da perda de sustento** (`econ::livelihood`, chave `lost_living`): a renda do campo que a regra
  acompanha é o dinheiro mais a comida.

Como a conta é feita (`econ::week::own_food_value`):

- **Só o que se come.** O valor vai até a necessidade de alimento básico das pessoas do estado. A sobra vendida já
  entra como dinheiro e não é contada de novo.
- **A preço de 1925.** O mesmo prato vale o mesmo em qualquer ano, então uma alta do preço na cidade não vira ganho
  para quem planta para si. A tela multiplica pelo nível de preços do mês, para somar com o dinheiro.
- **Dividida entre todos do estado**, porque é assim que a semana já reparte essa comida entre as famílias.

Nenhuma compra, imposto, salário ou PIB muda. A `lost_living` está fora do perfil `rd1`; sem ela, ligar a RC1 muda
só a tela, e a simulação fica idêntica.

### O que a medida deu

60 anos, cinco repetições, perfil `rd1` com `depot_ammunition` (igual ao `rd1` depois do #717) e `lost_living`
ligada nos dois casos. Queda média da renda do campo abaixo da própria tendência, de 1926 a 1984:

| | só dinheiro | com a comida | com ÷ sem (mediana) | menor a maior |
|---|---:|---:|---:|---:|
| Índia britânica | 6,0 % | 2,1 % | 0,35 | 0,35 a 0,37 |
| China | 6,9 % | 1,7 % | 0,24 | 0,24 a 0,25 |
| Brasil | 0,9 % | 0,8 % | 0,89 | 0,87 a 0,90 |
| EUA | 3,7 % | 2,9 % | 0,80 | 0,79 a 0,80 |

- **O critério escrito antes não passa, por causa do Brasil.** Ele pedia queda menor nos três países pobres em quatro
  de cinco repetições (passou nas cinco) e correção proporcionalmente maior neles do que nos EUA. A Índia e a China
  passam; o Brasil corrige 11 %, e os EUA, 20 %.
- **Por que o Brasil corrige pouco.** No jogo o camponês brasileiro tem pouca comida própria: de um quarto (1925) a um décimo (1984) do que
  recebe em dinheiro, contra 60 a 140 % na Índia. A queda dele já era pequena.
- **Por que os EUA corrigem mais do que a média sugere.** A comida é só 5 % do dinheiro na média do país. A explicação
  provável, não medida, é que as quedas estejam nos estados de renda baixa, onde a comida pesa mais.
- **O mundo não muda.** PIB e população de 1950 são idênticos nos cinco pares, e em 1984 a diferença arredonda para
  0,0 %. Só a política lê essa perda.

## Fontes

- Collins, *Animal power in European agriculture in the 20C*, rascunho, 2010
  ([bahs.org.uk](https://www.bahs.org.uk/RuralHistory2010/Papers/Collins.pdf)).
- FAO, *The State of Food and Agriculture 1952*
  ([fao.org](https://www.fao.org/4/ap640e/ap640e.pdf)).

Só números isolados, com citação. Nada de JST nem de COW.
