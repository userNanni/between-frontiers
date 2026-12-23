# Reivindicações: o que as encerra e quanto pesam com o tempo

**Situação:** estudo de 2026-12-23. No mesmo dia o dono aprovou a opção B (RV1) e as meias-vidas de 2 e 17 anos (RV2). As regras estão no código com as chaves `claim_treaty` e `claim_fades`, as duas desligadas; `relations.pt-BR.md`, "Reivindicações", diz como funcionam. A primeira parte traz as opções; a segunda, as fontes, caso a caso.

**Resposta curta:** a posição oficial do governo não se apaga só pela idade; o sentimento público pode se apagar, em ritmos muito diferentes. O que encerra uma reivindicação é um acontecimento: acordo, guerra ou desistência. **A recomendação é a B.**

## Parte 1: opções

### O que as fontes dizem (parte 2)

- **Duração:** quase 50 % das disputas acabam em 20 anos, mais 6 % até os 40 e mais 5 % até os 75 (Hassner, 160 disputas). Quem passa dos 20 anos quase não acaba mais. Há crítica: pode ser só que as fáceis saem primeiro.
- **Opinião que cai:** na Alemanha Ocidental, a aceitação da linha Oder-Neisse foi de 8 % (1951) a 61 % (1972).
- **Opinião que dura:** em 2019, 67 % dos húngaros diziam que partes de países vizinhos pertencem à Hungria, 99 anos depois de Trianon. O governo renunciou por tratado em 1996.
- **Gerações:** 75 a 100 anos depois da perda, a idade da pessoa não muda a resposta (Romênia, Hungria, Turquia e Alemanha). Logo, a troca de gerações sozinha não explica a queda.
- **Tipo de terra:** a China cedeu algo em 16 de 16 disputas de fronteira e em 0 de 3 das que tratava como pátria.
- **Não foi achada** medida de hostilidade entre governos por idade da reivindicação. Qualquer ritmo aqui é valor de desenho.

Resultados de estudos feitos sobre o COW ou o ICOW ficaram fora.

### O que o jogo faz sem as regras da opção B

| Fim da reivindicação | Sem as chaves | Com `claim_land` (desligada) |
|---|---|---|
| Data de fim em `claims.ron` | encerra | encerra |
| O alvo perde a terra (cessão, independência, guerra) | só a exigência da IA para, com `claim_held` | para em todos os lugares; volta se ele a retomar |
| Tratado em que o reivindicante reconhece a fronteira | não encerra, embora a cláusula exista (`Recognition`, `border`) | não encerra |
| Idade | não pesa | não pesa |

### Opções

- **A: parar em `claim_land`.** Nada novo. Fica de fora a renúncia por tratado, como a da Hungria em 1996.
- **B (recomendada): a reivindicação acaba por acontecimento, e o ressentimento cai aos poucos.** Duas regras:
  1. Enquanto valer um tratado em que o reivindicante reconhece a fronteira do alvo, a reivindicação não dá casus belli, exigência nem objetivo de frente. Se o tratado for rompido, ela volta.
  2. Depois do fim, por tratado ou por entrega da terra, a parte da hostilidade cai aos poucos, em vez de sumir no mês. Depois da entrega, a proposta é cair à metade em 2 anos, o ritmo que o agravo por exigência sem motivo já usa (`decay` 30). Depois da renúncia sem a terra, à metade em 17 anos, a queda alemã de 92 % para 39 % sem aceitar em 21 anos (conta minha; conta como recusa quem não opinou).
  A regra 2 precisa de um número por par no save.
- **C: toda reivindicação aberta perde força com a idade**, chegando, por exemplo, à metade em 20 anos. É simples, mas contraria Malvinas, Gibraltar e Hungria, e confunde "metade das disputas acabou" com "cada disputa pesa a metade".
- **D: a força segue o país**: pátria ou fronteira, regime, parentes do outro lado. É a mais próxima das fontes, mas pede classificar as 26 linhas à mão, e o termo de minoria já conta os parentes.

### Decisões do dono (2026-12-23)

- **RV1:** opção B. A regra 1 é `claim_treaty`; a 2, `claim_fades`, que guarda um número por par no save.
- **RV2:** meia-vida de 2 anos depois da devolução e de 17 depois da renúncia por tratado. São valores de desenho.

### Anotado sobre o dado

A linha da China contra o Japão começa em 1931, mas a China já pedira a devolução de Port Arthur e Dalny em 10/3/1923 (FRUS 1923, vol. I, doc. 658), e o Japão recusou. Isso não basta para mudar a data: o critério de `claims.ron` pede contestação da soberania entre 1925 e 1939, e a nota é de 1923 e contesta o arrendamento, não a soberania, que nele continuava chinesa. O cabeçalho do arquivo já deixa Kwantung sozinho de fora ("inside Manchuria from 1931"). Falta uma fonte de 1925 ou depois. O dado não mudou; a data mexeria na hostilidade entre os dois de 1925 a 1930.

## Parte 2: fontes

**Conclusão.** Metade das disputas acaba em cerca de 20 anos; as que passam disso quase deixam de acabar (mais 6% nos 20 anos seguintes e mais 5% até os 75 anos).
A posição oficial não se apaga só pela idade. Ela acaba por negociação, por guerra ou por desistência.
O apoio público pode cair em uma geração (Alemanha, 1951-1972) ou durar um século (Hungria). As fontes ligam a diferença a democracia, tratado, valor de pátria e parentes do outro lado.
Não achei medida publicada da hostilidade segundo a idade da reivindicação.

**Como ler.** *Fonte* = li o trecho no próprio trabalho ou documento. *Resumo* = li só o resumo ou o trecho mostrado pela busca. *Terceiro* = li em quem cita (inclui Wikipédia e imprensa). *Conta minha* = cálculo meu sobre números publicados. Os resultados de estudos feitos sobre o COW ou o ICOW ficaram de fora, pelos termos de uso desses dados. Nenhum arquivo de dados foi baixado.

### 1. Quanto duram

| Idade da disputa | Encerradas até ali | Ainda abertas (conta minha) | Encerramento médio por ano no trecho (conta minha) |
|---|---|---|---|
| 20 anos | "quase 50%" | cerca de 50% | cerca de 3,4% |
| 40 anos | mais 6% | cerca de 44% | cerca de 0,6% |
| 75 anos | mais 5% | cerca de 39% | cerca de 0,3% |

- A tabela vem de Ron E. Hassner, "The Path to Intractability", *International Security* 31(3), 2006/07, p. 109, com 160 disputas ([texto](http://www.rochelleterman.com/ir/sites/default/files/Hassner2007.pdf)). *Fonte.* A base é de Hassner e Hironaka (2002), que não li; a origem dos dados dela não foi conferida. As taxas supõem ritmo constante em cada trecho e não corrigem disputas ainda jovens.
- **A chance de acabar cai com a idade.** Hassner atribui isso ao enraizamento: a disputa fica mais coesa, a fronteira mais definida e os substitutos mais raros. Poder relativo, tamanho e valor do território não explicaram a duração (p. 114, nota 19). *Fonte.*
- **Há crítica.** Goddard, Pressman e Hassner, "Correspondence", *International Security* 32(3), 2007/08: durar sem acordo não prova que a disputa ficou mais intratável ([página](https://www.belfercenter.org/publication/correspondence-time-and-intractability-territorial-disputes)). *Resumo.* A queda da taxa também pode ser seleção: as fáceis saem primeiro.
- **História de fronteiras.** Abramson e Carter, "The Historical Origins of Territorial Disputes", *APSR* 110(4), 2016, apêndice, Tabela 16: mais variação histórica de fronteiras, mais meses em disputa (35,4 meses, erro-padrão 7,5; com controles 19,9, erro-padrão 10,3) ([apêndice](https://static.cambridge.org/content/id/urn:cambridge.org:id:article:S0003055416000381/resource/name/S0003055416000381sup001.pdf)). *Fonte.*

**Não encontrado:** mediana publicada (a de Hassner fica em 20 anos ou pouco mais, conta minha) e parcelas aos 10, 25, 50 e 100 anos.

### 2. O que as encerra

- Dan Altman, *International Organization* 74(3), 2020: a conquista não sumiu depois de 1945; passou a visar áreas pequenas ([página](https://www.cambridge.org/core/journals/international-organization/article/abs/evolution-of-territorial-conquest-after-1945-and-the-limits-of-the-territorial-integrity-norm/E81D1E3F2C34CB00D8501BFDB363A1AD)). *Resumo.*
- **Choque ou persuasão.** Hassner, pp. 137-138: o caso mais comum é choque sistêmico, choque tecnológico ou mudança de regime. O outro é o líder que redefine o território: Sinai (30 anos), Chamizal (69) e Peru-Equador (169). *Fonte.*

**China, 1949-2005** (M. Taylor Fravel, "Regime Insecurity and International Cooperation", *International Security* 30(2), 2005, Tabelas 1 e 2, pp. 56-59; dados próprios; [texto](https://www.belfercenter.org/sites/default/files/pantheon_files/files/publication/is3002_pp046-083_fravel.pdf)). *Fonte.*

| Tipo | Disputas | Com concessão chinesa | Encerradas |
|---|---|---|---|
| Fronteira terrestre | 16 | 16 | 14 |
| Pátria (Hong Kong, Macau, Taiwan) | 3 | 0 | 2, por devolução integral |
| Ilhas | 4 | 1 | 1 |

Fravel liga as concessões à insegurança interna do regime, que troca terra por cooperação do vizinho.

**Outros fatores**

| Fator | Resultado | Referência |
|---|---|---|
| Direito claro a favor de um lado | Facilita acordo final, 1945-2000 | Huth, Croco e Appel, *APSR* 105(2), 2011 ([página](https://www.cambridge.org/core/product/9EC623E7292F1FF679FD99B83AD2AA74)). *Resumo* |
| Reivindicação pequena | Mais chance de concessão, 1947-2000 | Schultz e Goemans, *International Theory* 11(3), 2019 ([página](https://www.cambridge.org/core/journals/international-theory/article/aims-claims-and-the-bargaining-model-of-war/57B708B1E97B47F1C8EFA87F044A2541)). *Resumo* |

**Não encontrado:** efeito isolado de rival comum; parcela própria para independência do território ou mudança de regime.

### 3. Quanto pesam na hostilidade ao longo do tempo

Não achei estudo que meça hostilidade por ano de idade da reivindicação. Os trabalhos abaixo medem partes: conflito armado, opinião ou discurso.

| Fator | Direção | Resultado | Referência |
|---|---|---|---|
| Modo da perda | Varia | Transferência pacífica e vitória esmagadora evitam conflito futuro melhor que violência sem decisão, 1900-92 | Jaroslav Tir, *CMPS* 20(2), 2003 ([página](https://ideas.repec.org/a/sae/compsc/v20y2003i2p59-83.html)). *Resumo; base não verificada* |
| Democracia longa | Cai | A terra perdida sai mais da definição de pátria. Oder-Neisse e Ístria/Dalmácia perderam força em ritmos diferentes; Taiwan e Golã, não | Shelef, "How Homelands Change", *JCR* 64(2-3), 2020 ([página](https://law-journals-books.vlex.com/vid/how-homelands-change-875450472)). *Fonte (primeiras páginas); dados próprios* |
| Idade da pessoa | Sem efeito | Romênia, Hungria, Turquia e Alemanha, 2020-21, perdas de 75 a 100 anos: −0,025 ponto (escala 0-100) por ano de idade, erro-padrão 0,041, N = 5.463 | Carter e Pop-Eleches, "Territorial Loss and Populism", Tabela 2 ([texto](https://pjesscarter.github.io/files/irredentism_populism.pdf)). *Fonte; pesquisa própria* |
| Religião e distância | Sobe | Religiosos +8,9 pontos; mais preocupação perto da fronteira perdida, exceto na Hungria e no oeste da Turquia | Idem |
| Posse histórica | Sobe | No Japão, aceitação de soberania ou uso conjunto cai de 42-45% para 25% (n = 2.621) | "Belief in territorial indivisibility…", *PSRM* ([texto](https://www.cambridge.org/core/product/926121D8BDE0FCEFD5E10B2542FF6DCD)). *Fonte* |
| Petróleo e minério | Cai | Na América do Sul, 1830-2001, Estados reivindicam *menos* terras com esses recursos | Soyoung Lee, *IO*, 2024 ([texto](https://www.cambridge.org/core/product/1FA81A15FD20FA12A335A36A6D69DD0B)). *Fonte; dados próprios* |
| Tipo de regime | Varia | Parcela dos casos possíveis que virou irredentismo, 1946-2014: democracia majoritária 5,8%; ditadura militar ou pessoal 4,5%; partido único 3,1%; democracia proporcional 1,2% | Hale e Siroky, "Irredentism and Institutions", *BJPS*, p. 508 ([texto](https://repository.essex.ac.uk/33887/1/irredentism-and-institutions.pdf)). *Fonte; dados próprios* |

- **Gerações: a evidência diverge.** Carter e Pop-Eleches não acham efeito de idade um século depois. No caso alemão, a mudança é atribuída em parte à troca de geração (item 4).
- **Educação nacionalista.** Não achei estudo causal sobre ensino de território perdido.
- **População trocada ou expulsa.** Não achei estimativa geral, só os casos alemão e careliano.

### 4. Casos

| Caso | Datas | Trajetória |
|---|---|---|
| Oder-Neisse | 1945; tratado 1970; final 1990 | Caiu em cerca de 20 anos |
| Alsácia-Lorena | 1871-1918 | Caiu na maioria; retomada parcial entre jovens instruídos; acabou por guerra |
| Carélia | Tratado de paz 1947 | Sem reivindicação oficial; minoria apoia |
| Hungria/Trianon | 1920; tratado com a Romênia 1996 | O Estado renunciou; a opinião persiste |
| Gibraltar | 1713 até hoje | Oficial persiste; prioridade pública baixa |
| Malvinas | 1833 até hoje | Persiste com apoio alto |
| Bolívia e o mar | Trégua 1884, tratado 1904, até hoje | Persiste após derrota na corte |
| Weihaiwei | Devolução em 1930 | Acabou por acordo |
| Kwantung | Cobrança ao menos desde 1923; fim japonês em 1945 | Acabou por guerra |
| Hong Kong e Macau | Acordos de 1984 e 1987 | Acabou por acordo, sem concessão chinesa |
| Curilas do Sul | 1945 até hoje | Oficial persiste; jovens conhecem menos |
| Kars e Ardahan | 1945-1953 | Retirada pelo reivindicante em 8 anos (conta minha) |

**Oder-Neisse.** Alemães ocidentais que aceitavam a linha, pesquisas Allensbach:

| 1951 | 1959 | 1962 | 1967 | 1972 |
|---|---|---|---|---|
| 8% | 12% | 26% (50% contra) | 46% (35% contra) | 61% (16% contra) |

Depois de 1972 o instituto parou de perguntar. Os expulsos eram 21,5% da população em 1961. O Tratado de Varsóvia é de 7/12/1970, e o reconhecimento final, de novembro de 1990. A aceitação superou a rejeição entre 1962 e 1967, antes do tratado (conta minha). Sato, *European Journal of Cultural and Political Sociology*, 2014 ([texto](https://www.t.hosei.ac.jp/~ssbasis/OderNeisse.pdf)). *Fonte; os números são de Allensbach citados por Sato.*

**Alsácia-Lorena.** A pressão caiu antes de 1914, com ressalva.
- Em 1911 a geração de 1870 estava em declínio e o refrão patriótico era "un bruit de fond". Georges Bischoff, *Revue d'Alsace* 144, 2018, pp. 343-363 ([texto](https://journals.openedition.org/alsace/3517)). *Fonte.*
- Em 1906, 36% dos recrutas ignoravam a derrota de 1870, e cerca de metade ouvira falar da anexação. É Eugen Weber, citado por Bertrand Hozé, tese, Université de Metz, 2000 ([tese](https://hal.univ-lorraine.fr/tel-01775493/document)). *Terceiro.*
- A mesma tese registra retomada do patriotismo entre jovens instruídos em 1912-13, com amostra pouco representativa. *Fonte.*
- Bertrand Joly, "La France et la Revanche (1871-1914)", *RHMC* 46-2, 1999: desejo real, mas "totalement platonique" ([página](https://www.persee.fr/doc/rhmc_0048-8003_1999_num_46_2_1965)). *Terceiro, via Hozé.*

**Carélia.** Em 2005, 62% dos finlandeses não queriam a devolução e cerca de 30% queriam; entre 15 e 24 anos, 39% queriam; entre pessoas de origem careliana e parentes, 42% (n = 1.001). Foram evacuadas 410 mil pessoas ([ERR](https://www.err.ee/434719/enamus-ei-soovi-karjalat-tagasi)). *Terceiro (imprensa).* O presidente Kekkonen tentou a devolução até 1972 ([Wikipédia](https://en.wikipedia.org/wiki/Karelian_question)). *Terceiro.*

**Hungria/Trianon.**
- Em 2019, 67% dos húngaros diziam que partes de países vizinhos pertencem à Hungria; a mediana de 16 países foi 35% ([Pew, 2020](https://www.pewresearch.org/global/2020/02/09/nato-seen-favorably-across-member-states/)). *Fonte.*
- Para 54% o tratado nunca deve ser aceito, mas 51% dizem que ele não é mais relevante hoje ([OSW](https://www.osw.waw.pl/sites/default/files/PV_EN_Trianon.pdf)). *Fonte.*
- Parte das terras voltou em 1938-41 e foi perdida de novo em 1947 (OSW). *Fonte.*
- No tratado de 16/9/1996 com a Romênia, art. 4, as partes declaram não ter reivindicações territoriais e que não as farão no futuro ([ONU](https://treaties.un.org/doc/Publication/UNTS/Volume%201966/volume-1966-I-33604-English.pdf)). *Fonte.* São 76 anos após Trianon (conta minha).

**Gibraltar.** Cedido em 13/7/1713. A Espanha mantém a reivindicação mesmo com o acordo político de 11/6/2025 ([Chancelaria espanhola](https://exteriores.gob.es/en/PoliticaExterior/Paginas/Gibraltar.aspx)). *Fonte.* Em 2013, 48% dos espanhóis queriam soberania espanhola e 28% conjunta; a importância era 5,7 em 10, e o apoio a ação militar, 3 em 10 ([Elcano](https://realinstitutoelcano.org/en/analyses/gibraltar-and-public-opinion-in-the-uk-and-spain)). *Fonte.*

**Malvinas.** Disputa desde 1833, guerra em 1982 ([Wikipédia](https://en.wikipedia.org/wiki/Falkland_Islands_sovereignty_dispute)). *Terceiro.* Numa pesquisa divulgada pelo governo argentino, 81,4% querem seguir reclamando e 10,2% não; a página não indica o ano ([Chancelaria argentina](https://cancilleria.gob.ar/es/mas-del-80-por-ciento-de-la-poblacion-argentina-respalda-el-reclamo-de-soberania-sobre-malvinas)). *Fonte (parte interessada).*

**Bolívia e o mar.** Trégua em 4/4/1884 e tratado em 20/10/1904 ([Wikipédia](https://en.wikipedia.org/wiki/Treaty_of_Peace_and_Friendship_of_1904_between_Chile_and_Bolivia)). *Terceiro.* Em 1/10/2018 a Corte de Haia decidiu que o Chile não tem obrigação de negociar ([CIJ](https://www.icj-cij.org/case/153)). *Fonte.* Em 2023, 52% queriam continuar reclamando ([eju.tv](https://eju.tv/?p=3394929)). *Terceiro.* Em 2011, 53% dos jovens de 18 a 30 anos aceitavam troca de terras, e 61% das pessoas de 45 a 57 anos eram contra ([eju.tv](https://eju.tv/?p=131151)). *Terceiro.*

**China e os arrendamentos.**
- **Kwantung.** A cobrança é anterior a 1931. Em 10/3/1923 a China pediu a anulação dos acordos de 1915 e a devolução de Port Arthur e Dalny, cujo prazo original estava por vencer ([FRUS 1923](https://history.state.gov/historicaldocuments/frus1923v01/d658)). *Fonte.* O Japão recusou ([Hansard, 20/3/1923](https://api.parliament.uk/historic-hansard/written-answers/1923/mar/20/japan-and-china)). *Fonte.*
- O prazo fora estendido a 99 anos em 1915, o que daria 1997 (conta minha, a partir de 1898). O domínio japonês acabou em 1945; a União Soviética usou a base e a entregou em 1955 ([Wikipédia](https://en.wikipedia.org/wiki/Kwantung_Leased_Territory)). *Terceiro.*
- **Weihaiwei.** O Reino Unido ofereceu a devolução em Washington (1922), assinou em 18/4/1930 e devolveu em 1/10/1930 ([Hansard, 5/5/1930](https://api.parliament.uk/historic-hansard/commons/1930/may/05/wei-hai-wei-rendition)). *Fonte; a data de outubro é a prevista no debate.*
- **Hong Kong e Macau.** Acordos em 1984 e 1987 (Fravel, Tabela 1). *Fonte.*

**Curilas do Sul.** Em 1956 Moscou ofereceu Shikotan e Habomai; não houve tratado de paz ([Wikipédia](https://en.wikipedia.org/wiki/Kuril_Islands_dispute)). *Terceiro.* Em 2023, conheciam bem ou em parte o problema 70,0% das pessoas com 70 anos ou mais e 51,0% das de 18 a 29 (somas minhas); a idade média dos ex-moradores era 89,3 anos ([Gabinete do Japão](https://www8.cao.go.jp/hoppo/shiryou/kaigi/pdf/250430_shiryou3.pdf)). *Fonte.* A pergunta mede conhecimento, não apoio.

**Kars e Ardahan.** Moscou fez a exigência em 7/6/1945 e a retirou em 1953, após a morte de Stalin; a Turquia entrara na OTAN em 1952 ([Wikipédia](https://en.wikipedia.org/wiki/Soviet_territorial_claims_against_Turkey)). *Terceiro.*

### 5. O que ficou sem resposta

- Mediana publicada e parcelas abertas aos 10, 25, 50 e 100 anos.
- Hostilidade entre os Estados por idade da reivindicação.
- Efeito isolado de ensino nacionalista, população trocada e rival comum.
- Números de Shelef (2020): só li as primeiras páginas.
- Tabelas de duração e desfecho de Huth (1996), Huth e Allee (2002) e Kocs (1995): não achei texto aberto.
- Apoio por idade em Gibraltar e nas Malvinas.
