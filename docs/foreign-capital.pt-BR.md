# Capital entre países: o fundo que investe fora (fase 4)

Estado: desenho; decisões C1 a C7 tomadas pelo dono em 2026-11-17 (seção 5). O estudo e a conta
do retorno estão em `late-industrialization.pt-BR.md` (parte 2). O contrato puro está em
`crates/bf-sim/src/foreign_capital.rs`, fora do tick. Este documento diz como ele entra no tick:
em que passo do agendador, o que o save guarda, como se testa e o que o dono decide.

## 1. Como é na vida real, e se a diferença importa

- **O fluxo é gradual, mas feito de projetos.**
  - O investimento direto chega como fábricas, cada uma com data, dono e contrato.
  - O estoque cresce por camadas. Cada camada guarda as condições do ano em que entrou: a lei,
    a parcela do sócio e o prazo da empresa mista.
  - Na China, o investimento direto recebido no ano passou de 0,03 % do PIB em 1980 a 1,1 % em
    1991 e 6,2 % em 1993 (`data/history/fdi.csv`), depois que a lei e as zonas abriram. Subiu
    ano a ano, não de uma vez.
- **O fluxo responde ao retorno com atraso.** Entre decidir e produzir há a obra. No jogo, o
  atraso é a fila de construção que já existe; não é um atraso inventado.
- **O contrato não muda com a lei.** Uma empresa mista de 1985 segue com o prazo de 1985 mesmo
  que a lei mude em 1990. Só a estatização mexe na fábrica existente
  (`late-industrialization.pt-BR.md`, "A nacionalização futura").
- **A diferença importa?** Sim, em dois pontos.
  - A passagem da fábrica ao sócio no fim do prazo depende do ano de cada camada.
  - Uma estatização mede quanto de cada dono foi tomado.

  Um estoque único por país, sem camadas, não sabe quando cada fábrica passa ao sócio, nem de
  quem era o que foi tomado. Por isso o estoque é guardado por camada: lugar, tipo de edifício,
  dono, ano e contrato.

## 2. O que entra no estado

`GameWorld::foreign`, campo novo **no fim** do mundo salvo, com duas partes:

| Parte | O que guarda | Tamanho |
|---|---|---|
| `stakes` | camadas: estado, tipo de edifício, país dono, níveis de propriedade estrangeira, parcela do sócio local, ano, prazo e modo de passagem | esparso: só onde houve investimento |
| `expropriations` | por país: as estatizações sem pagamento (ano, parcela tomada), para o prêmio que dura uma geração | algumas linhas por país, no século |

- As camadas **não entram na `Plant`**. A planta continua sendo estado × tipo, com níveis; a camada
  diz quantos desses níveis são de quem.
- Quando a planta perde níveis (depreciação, fechamento por prejuízo), as camadas perdem na mesma
  proporção, em ordem fixa.
- O estado só entra no hash quando não está vazio. **Sem nenhum investimento feito, o hash é o da
  `main`.**

### As fábricas das colônias

**Como é hoje.** A colônia não é outro país na economia: é um conjunto de regiões do mercado da
metrópole, marcadas `colony` (`econ::Region`). Dividem com a metrópole o mesmo fundo, o mesmo
Tesouro e a mesma moeda. A lei colonial muda os efeitos nessas regiões. No lucro de uma fábrica
colonial (`week.rs`, divisão entre donos, Estado e fundo):
- o dividendo dos donos fica com os capitalistas e proprietários que moram naquela região, se
  houver;
- se não houver, vai para o fundo do mercado, que é o da metrópole;
- o que não é dividendo vai para o mesmo fundo, e a parte estatal vai para o Tesouro da metrópole.

O fundo da metrópole já investe nas regiões coloniais como investe em casa. Na independência
(`borders::op`), a região passa ao mercado novo com as fábricas, e a metrópole perde tudo, sem
indenização e sem nenhum resto de propriedade.

**O que a camada muda.** Nada enquanto a colônia é colônia. Para a economia, fábrica colonial é
fábrica de casa, e não há camada estrangeira entre a metrópole e a própria colônia. A camada passa
a existir em dois casos:
1. **Capital de um terceiro país.** Uma fábrica americana no Congo belga é camada americana numa
   região do mercado belga. Vale a lei de capital da Bélgica para as regiões coloniais.
2. **Na independência.** Esta é a pergunta para o dono (decisão 6). Na vida real, as fábricas da
   metrópole em geral seguiram dela depois da independência, até serem compradas ou estatizadas
   anos depois (o canal de Suez, o cobre do Congo, o petróleo da Argélia; as datas entram com
   fonte no PR que fizer a regra). No jogo de hoje, elas
   passam inteiras ao país novo no dia da independência. Com a camada, a independência poderia
   criar camadas da ex-metrópole sobre as fábricas que o fundo dela construiu. Isso daria ao jogo o
   ciclo real: remessa de lucro para fora, e mais tarde uma estatização com memória e prêmio de
   risco.

O jogo hoje não sabe quem construiu cada nível de uma fábrica colonial: o fundo é um só para
metrópole e colônias. Para semear a camada na independência, seria preciso uma de duas coisas:
- marcar, desde 1925, os níveis que o fundo construiu em regiões coloniais;
- ou, na independência, tratar como da metrópole todos os níveis não estatais, menos uma parcela
  dos donos locais.

## 3. Onde entra no agendador

| Passo | Sistema e cadência | O que faz |
|---|---|---|
| **Escolher onde investir** | `economy-investment`, mensal (dia 8), depois das obras em casa | Lê a sobra de cada fundo (`InvestmentChanges::leftover`, já exposta e fora do hash). Monta os lugares candidatos e reparte com `foreign_capital::allocate`. Põe as obras na fila do país de destino, pagas pelo fundo da origem, com a camada criada quando a obra termina |
| **Remessa do lucro** | `economy-week`, semanal (segunda), onde o lucro se divide entre donos, Estado e fundo (`week.rs`, `to_owners`) | A parte estrangeira do lucro de cada planta com camada sai do país de destino e entra no fundo da origem (`foreign_capital::remittance`), menos o que é reinvestido lá |
| **Contrato e estatização** | `economy-year`, anual (1º de janeiro), depois da política | Passa ao sócio as camadas cujo prazo venceu (`local_share`). Quando a lei de capital vira fechada com camadas no país, ou a economia vira planificada, as camadas viram do Estado e a estatização vai para a memória |
| **Técnica transferida** | `research`, mensal (dia 22) | O canal de imitação do #79 ganha o termo da planta estrangeira: `transfer_rate`, a parcela estrangeira dos níveis de cada grupo |
| **Influência** | `influence`, mensal, quando entrar no tick (desenho em `influence.pt-BR.md`) | O canal "investimento", hoje dormente, lê as camadas: o valor das plantas de B cujo dono é A, sobre o PIB de B |

**Quem pode investir onde:**
- a lei do destino abre a porta: `foreign_investment` maior que zero, com a parcela estrangeira
  permitida pela lei;
- o reconhecimento é condição: capital não vai de quem não reconhece para quem não é reconhecido
  (`treaties.pt-BR.md`, "Reconhecimento");
- a cláusula `capital_protection` de um tratado em vigor baixa o prêmio de risco entre as partes;
  estatizar contra ela é quebra de tratado.

**Candidatos a destino** (o custo depende disto):
- só os tipos de edifício que rodam cheios no país de origem (a planta estrangeira vende para fora:
  `late-industrialization.pt-BR.md`, seção 1 da parte 2);
- só os estados com trabalhadores ociosos;
- só os países cuja lei não fecha a porta.

**Dinheiro:** transferências em unidades reais a preço-base, as mesmas do fundo e do Tesouro. O
efeito no câmbio fica para quando entrar o balanço de pagamentos (decisão 4).

## 4. Como se testa

- **Conservação** (teste de unidade e uma semana do jogo):
  - investir fora tira do fundo da origem exatamente o que entra como obra no destino;
  - a remessa tira do destino exatamente o que entra no fundo da origem;
  - a soma mundial de fundos, tesouros e poupanças, antes e depois de cada passo, muda só pelo
    que a produção e o consumo da semana mudam, e não pelo movimento entre países;
  - a renda mundial da semana é a mesma com e sem a remessa: só muda quem recebe.
- **Neutralidade:**
  - com todas as portas fechadas por lei, o hash de 10 e de 101 anos é o da `main`;
  - com o estado vazio, nada entra no hash.
- **Direção** (critérios de `late-industrialization.pt-BR.md`, seção 7 da parte 2, rodadas com
  `BF_LAWS`):
  - China fechada: zero de investimento recebido;
  - China com empresa mista em 1979 e zonas em 1980: investimento recebido acima de 1 % do PIB
    antes de 1995;
  - Índia aberta em 1991: perto de 1 % nos anos 2000;
  - país rico e aberto não vira destino por salário;
  - quem estatiza recebe menos da metade do fluxo de antes por pelo menos dez anos;
  - referência: `data/history/fdi.csv`.
- **Save antigo:** o campo novo vai no fim do mundo salvo e vazio. O `decode_world` já tenta o save
  antigo completado com zeros no fim, e um vetor vazio é um zero em postcard. O hash não muda
  (estado vazio fora do hash). Entra no teste `saves_of_every_layout_load_with_their_hash`.
- **Determinismo:** a repartição já não depende da ordem dos destinos (teste do contrato). No tick,
  as camadas ficam em ordem de criação, e as reduções seguem a ordem de id. Rodada de 101 anos com
  troca de threads e salvar/recarregar.
- **CPU:**
  - por mês, poucos países com sobra, vezes os tipos cheios na origem, vezes os estados com
    ociosos nos países abertos: dezenas de milhares de avaliações de `site_return`, cada uma
    poucas multiplicações;
  - por semana, a remessa percorre as camadas, algumas centenas a poucos milhares no fim do
    século;
  - meta: menos de 5 % no sistema `economy-investment` e menos de 1 % na semana, contra a `main`.

## 5. Decisões do dono

Decididas em 2026-11-17:

| | Decisão | O que vale |
|---|---|---|
| C1 | Camadas fora da planta | sim, como na seção 2 |
| C2 | Estoque de 1925 | zero agora; **semear depois**, num PR de dados, quando houver fonte utilizável. Candidato para os EUA: Lewis (1938). Reino Unido e França ficam como dependência anotada |
| C3 | Veto nos dois sentidos | sim, `SetCapitalEmbargo` |
| C4 | Câmbio | remessa sem efeito no câmbio agora; o efeito entra com o balanço de pagamentos |
| C5 | Técnica pela planta estrangeira | sim, como **efeito de primeira ordem** ("isso é muito importante para o processo de globalização"): a tela do país mostra quanto da difusão vem de fábrica estrangeira, e a direção é testada contra `fdi.csv` |
| C6 | Fábricas da colônia na independência | decidida em 2026-11-17: **sim às cinco partes** do padrão da seção 7 (C6a acordo sem cláusula; C6b cláusula `ColonialPlants`; C6c revolta; C6d terra fora da camada; C6e indenização posterior, que pode ser renegociada e pode não ser cumprida) |
| C7 | Parte dos donos locais na independência | decidida em 2026-11-17: **a densidade de capitalistas da colônia sobre a da metrópole, até 1** (`foreign_stakes::local_owners`), no lugar da "fração do dividendo que, no último ano, ficou com os capitalistas da própria região" da decisão 6, que no código vira tudo ou nada (a divisão semanal dá o dividendo inteiro de um estado aos capitalistas dele se houver um só). Na Nigéria de 1925: 2.137 níveis britânicos em 108 plantas |

O texto abaixo é o que foi levado ao dono, com a recomendação de cada uma.

1. **Camadas fora da planta, por lugar, tipo, dono e ano.**
   - **Recomendação:** sim, como na seção 2.
   - **Teste:** a passagem ao sócio no fim do prazo e a estatização parcial dão os números do
     contrato, camada por camada.
   - **Custo:** uma tabela esparsa no save. A alternativa, um dono na própria planta, não guarda
     camadas de anos diferentes nem dois donos no mesmo estado.
2. **Estoque de 1925: zero ou semeado.**
   - **Fontes conferidas** (existência, cobertura e licença; nenhum número tirado delas):

     | Fonte | Onde está aberta | Cobertura | Licença | Serve? |
     |---|---|---|---|---|
     | Cleona Lewis, *America's Stake in International Investments* (Brookings, 1938) | Internet Archive, cópia da Digital Library of India `in.ernet.dli.2015.223914` (PDF e OCR legíveis) | **só os EUA como dono**: investimento direto por país de destino (apêndice D) e carteira por país devedor (tabela E-5), em 1897, 1908, 1914, 1919, 1924, 1929 e 1935 | obra americana de 1938; não achei renovação de copyright no registro de 1963 a 1968, logo está em domínio público nos EUA (inferência da busca, não parecer) | em parte: a linha dos EUA de 1924 e 1929 |
     | Royal Institute of International Affairs, *The Problem of International Investment* (1937) | Internet Archive (`bmshri.problemofinterna0000unse_m1m5`; reimpressão de 1965 em `in.ernet.dli.2015.149924`) | Reino Unido, EUA e França como donos, com os países devedores um a um, de anos variados e compilados de terceiros | incerta: obra britânica de autores nomeados, ainda vendida; a marca "domínio público" do arquivo não garante | não, até haver parecer da licença |
     | Liga das Nações, *Balances of Payments* (anual, anos 1920 e 1930) | National Library of Scotland (volumes de 1935 e 1937 abertos; 1926 a 1930 não achados) | fluxos por país declarante; alguns países trazem passivo e ativo externo, sem o país da outra ponta | copyright da ONU, uso não comercial e de pesquisa (CC BY-NC-ND), sem raspagem | não: não diz quem é dono de quê |
     | ONU, *International Capital Movements during the Inter-War Period* (1949) | só a reimpressão de 1979, em empréstimo controlado; a biblioteca da ONU não tem o arquivo | não conferida | copyright da ONU | não |
     | Twomey (tabelas do site do autor) e Dunning | Twomey só no Wayback Machine; Dunning só em livro | Twomey: países de destino em 1913, 1929 e 1938, parcela do PIB | sem licença declarada; copyright do autor | não |

   - **Revisão de 2026-11-24 (CS1, ao dono):** também foram vistas, para 1925 por credor e por
     devedor: Feis, *Europe, the World's Banker 1870–1914* (1930), que para em 1914 (Reino Unido,
     França e Alemanha como donos; não serve para 1925 sem extrapolar); Woodruff, *Impact of
     Western Man* (1966), com tabelas de 1914 e 1938, não de 1925, e licença incerta. Nenhuma fonte
     aberta dá o estoque de 1925 por credor e por devedor para todos os donos: só o Lewis, para os
     EUA como dono. O que o jogo guarda em 1925 como posição externa: as camadas de capital
     estrangeiro em zero; os títulos do governo no exterior (`Money::debt_abroad`, `debt_fx`) em
     zero; as dívidas entre Estados por tratado (`treaty::Ledger`, `war_debts`) com fonte; e os
     créditos privados da chave `capital_follows_rate`, semeados por valores de desenho. A pergunta
     ao dono (CS1): semear só os EUA atrás de chave, ou esperar fonte para os outros credores; a
     recomendação do orquestrador é esperar, porque os EUA como único dono estrangeiro em 1925 é
     falso justamente onde o capital externo mais pesa (Argentina, Índia, Egito).
   - **Recomendação:** começar em zero neste passo. Depois, um PR de dados semeia o estoque
     americano por país de destino a partir do Lewis: interpolado entre 1924 e 1929, direto
     separado de carteira (só o direto vira camada), com a interpolação anotada. Os donos
     britânico, francês, holandês e alemão ficam como dependência anotada até haver fonte de
     licença clara. O dono decide se esse semeio parcial entra. Ele torna os EUA o único dono
     estrangeiro em 1925, o que é perto do real no México, em Cuba e no Canadá e falso na
     Argentina, na Índia e no Egito, onde o dono era britânico.
   - **Teste:** com zero, o hash dos primeiros meses é o da `main`. Com o semeio, a soma das
     camadas americanas por país bate com a tabela do Lewis interpolada.
   - **Custo:** com zero, o capital estrangeiro de 1925 não existe no jogo até alguém investir. O
     semeio americano é um PR de dados pequeno, com a tabela transcrita à mão do apêndice D.
3. **O que o jogador comanda.** Já decidido em 2026-11-16: a lei do próprio país e uma lista curta
   de países vetados.
   - **Recomendação:** o veto entra como comando (`SetCapitalEmbargo`) e vale nos dois sentidos:
     não investir lá e não aceitar de lá.
   - **Teste:** com o veto, nenhuma camada entre os dois.
   - **Custo:** baixo, um comando e uma lista no estado do país.
4. **Câmbio.**
   - **Recomendação:** transferências em unidades reais agora, sem efeito no câmbio. O câmbio passa
     a ler o saldo de capital quando o balanço de pagamentos entrar com o comércio.
   - **Teste:** conservação em unidades reais.
   - **Custo:** um país que recebe muito capital não valoriza a moeda por isso até lá; fica
     anotado.
5. **Técnica pela planta estrangeira, já neste passo.**
   - **Recomendação levada:** sim, com o termo `transfer_rate`, que já existe.
   - **Decidido (C5): efeito de primeira ordem.** Isso muda três coisas:
     - **Na tela do país:** a aba de pesquisa mostra, por grupo de técnica, a difusão do mês
       repartida em três partes: a do canal de imitação sem fábrica estrangeira, a parte que vem
       das fábricas estrangeiras e a parte que vem da entrega de técnica ao sócio. Mostra também a
       parcela estrangeira dos níveis desse grupo no país.
     - **No contrato:** `FOREIGN_SPILLOVER` e `PARTNER_SPILLOVER` deixam de ser valores de desenho
       fixos e passam a ser calibrados na rodada de direção do passo 5, como o resto do canal.
     - **Na direção:** os tigres (Coreia, Taiwan, Singapura) e a China depois de 1978 devem ganhar
       técnica mais depressa à medida que o investimento direto recebido sobe em `fdi.csv`. Os
       mesmos países com as portas fechadas por `BF_LAWS` servem de contraprova: a mesma
       trajetória sem as fábricas estrangeiras precisa ficar visivelmente atrás.
   - **Teste de unidade:** com 20 % dos níveis de um grupo em mãos estrangeiras, a difusão anda
     1,2 vez mais rápido; com a exigência de entrega ao sócio, 1,4 vez (valores de desenho, até a
     calibração).
   - **Custo:** uma leitura das camadas por mês no sistema de pesquisa, e três números a mais por
     grupo no que a tela lê.
6. **A independência e as fábricas da ex-metrópole** (seção 2, "As fábricas das colônias").
   Aberta: a regra abaixo foi a primeira proposta, e o estudo da seção 7 a substitui.
   - **Recomendação levada:** na independência, os níveis privados das fábricas não agrícolas da região
     viram camada da ex-metrópole, sem contrato, menos a parte dos donos locais. Essa parte é a
     fração do dividendo que, no último ano, ficou com os capitalistas da própria região. É a
     segunda saída da seção 2, e não pede marcar nada desde 1925.
   - **O acordo de independência pode mudar o padrão** (com o thread dos tratados). Hoje
     `treaty_exec` já cria país novo por acordo (`ReleaseCountry`, que vira `borders::Secede`) e
     põe no livro a dívida com que o país nasce (`Debt`, `DebtTerm::Agreement`). Entra uma
     cláusula nova, `ColonialPlants { kept }`, executada logo depois do território, como a dívida:
     - **sem a cláusula, num acordo:** vale a regra padrão acima;
     - **`kept` = 1:** tudo fica com a ex-metrópole, inclusive a parte dos donos locais;
     - **`kept` entre 0 e 1:** a ex-metrópole guarda essa parte da regra padrão;
     - **`kept` = 0 com uma cláusula `Debt` no mesmo acordo:** nada fica com a ex-metrópole; o país
       novo compra as fábricas e a indenização vai para o livro de dívida, com os termos do acordo;
     - **independência por revolta, sem acordo** (a operação de fronteira sem tratado): nenhuma
       camada, como hoje. As fábricas passam inteiras ao país novo e não há indenização. Isso não
       conta como estatização, porque não havia camada para tomar. Enquanto a ex-metrópole não
       reconhecer o país novo, a regra do reconhecimento já barra o capital entre os dois.
   - **Teste:**
     - uma colônia sem capitalistas próprios sai da independência com camada da ex-metrópole em
       todas as fábricas privadas;
     - a remessa começa na semana seguinte;
     - estatizar em seguida gera a memória e o prêmio de risco;
     - antes de qualquer independência, o hash é o da `main`;
     - com o acordo, `kept` = 1 dá a camada inteira, e `kept` = 0 com dívida não dá camada e põe a
       linha no livro, de valor igual ao das fábricas pela regra padrão;
     - a mesma independência por revolta não deixa camada nem dívida.
   - **Custo:** uma regra na operação de fronteira, a leitura do dividendo por região (que hoje
     não é guardado) e uma cláusula a mais no catálogo dos tratados, sem tipo de tratado novo. Fica para o passo 4, junto com a estatização. A alternativa é deixar como
     hoje, com tudo passando ao país novo; aí o ciclo de remessa e estatização dos anos 1950 a
     1970 não aparece.

## 6. Ordem dos PRs

1. Este desenho, em rascunho.
2. Estado e camadas no save, sem fluxo, com hash igual ao da `main` (`foreign_stakes`, neste mesmo
   PR, assumindo a decisão 1).
3. Fluxo mensal e remessa semanal, com os testes de conservação (seção 8).
4. Contrato, estatização e técnica, em duas partes:
   - **4a. Fábricas da colônia (C6a, C6c sem garantia) e o 1º de janeiro.** Feito:
     - **Independência:** na secessão de uma região colonial, por acordo ou por revolta, os
       níveis privados das plantas que não são fazenda, nem públicas, nem informais viram camada
       da ex-metrópole, sem contrato, menos a parte dos donos locais
       (`foreign_stakes::colonial_stakes`). A parte do Estado (`state_ownership` da lei colonial
       da véspera) passa ao país novo. Níveis que já são de outro dono estrangeiro ficam com ele.
     - **Parte dos donos locais (C7, decidida pelo dono em 2026-11-17):** a regra levada
       era "a fração do dividendo que, no último ano, ficou com os capitalistas da região". No
       código ela vira tudo ou nada: a divisão semanal dá o dividendo inteiro do estado aos
       capitalistas dele se houver um só (`econ::week`). Toda região da Nigéria tem algum, e
       nenhuma camada nascia. Entra no lugar a densidade de capitalistas no estado sobre a da
       metrópole em casa, até 1 (`foreign_stakes::local_owners`). Com ela, a Nigéria de 1925
       sai com 2137 níveis britânicos em 108 plantas.
     - **1º de janeiro, depois da depreciação** (`foreign_stakes::january`):
       - sai a camada cujo contrato já passou a planta inteira ao sócio; os níveis ficam na
         planta, agora do país;
       - em cada estado cuja lei em vigor fecha o capital (`foreign_investment` até a do
         `closed_capital`) ou planifica a economia (`state_ownership` de 900‰ para cima), as
         camadas e as obras pagas de fora na fila passam ao país sem pagamento. Onde a lei de
         casa do país (não a das colônias) toma, o lucro retido de fora também passa;
       - a memória ganha uma linha por dono tomado, com a parcela do capital estrangeiro do país
         (camadas pelo custo de um nível ali) que era dele. As linhas de um mesmo janeiro somam a
         parcela tomada do todo, e o prêmio de risco já soma as linhas. O formato do save não
         muda.
       - A lei lida é a do dia: uma lei aprovada no ano toma no janeiro seguinte. Na revolta com
         o capital fechado ao nascer, a C6c pede "na hora"; aqui é no 1º de janeiro seguinte.
   - **4b.** A estatização com pagamento (c), a compra (j), a diluição pela lei (k), a cláusula
     `ColonialPlants` com garantia e paridade (C6b, com o thread dos tratados), a técnica
     (`transfer_rate` no canal de imitação, C5) e o termo do contrato nas leis.
5. Canal de influência e rodadas de direção (China e Índia).

Cada passo fecha com o hash ou com a rodada, e o placar de investimento direto contra `fdi.csv`
entra no passo 5.

## 7. As fábricas da metrópole na independência: o estudo da C6

O dono pediu: "veja historicamente como isso aconteceu, a história irá nos revelar quais os
fluxos possíveis". Esta seção traz os desfechos reais, quando cada um aconteceu e quanto tempo
levou. Deles saem as opções da cláusula `ColonialPlants` e o padrão de cada situação. As datas e
os valores ficam com a fonte na rodada de referência; a regra não depende de nenhum deles.

### Como é na vida real

**Os desfechos possíveis.** Os pedidos (a) a (g) apareceram todos, e o estudo achou mais seis,
de (h) a (m).

| | Desfecho | Casos |
|---|---|---|
| a | o dono estrangeiro fica e remete o lucro | Índia (casas britânicas, saindo aos poucos nos anos 1950 a 1970); Union Minière no Congo até 1967; Fria na Guiné; Malásia até os anos 1970 |
| b | compra com empréstimo ou com dinheiro da metrópole | Irlanda (terra comprada com empréstimos da Land Commission antes de 1922); Quênia (Million-Acre Scheme, desde 1962, com doações e empréstimos britânicos); Zimbábue nos anos 1980; Zâmbia 1969 (51 % comprados com títulos) |
| c | estatização com indenização | petróleo na Índia, 1974–77; petróleo da Argélia, 1971; Birmânia 1963; Suez, acertado em 1958 |
| d | estatização sem indenização, seguida de sanção ou litígio | Indonésia 1957–58; Union Minière 1967 (a SGM se recusa a vender o cobre); Guiné 1961; Uganda 1972; Zimbábue 2000; Irlanda 1932 (anuidades retidas, guerra tarifária) |
| e | garantia ou direito de paridade com prazo, no acordo | Mesa-Redonda (Indonésia, 1949); Évian (Argélia, 1962); Lancaster House (Zimbábue, 10 anos); Bell Trade Act (Filipinas, até 1974) |
| f | saída dos colonos | Argélia (quase um milhão em meses de 1962); Angola e Moçambique (463 mil retornados em 1977); Guiné 1958; asiáticos de Uganda em 1972 |
| g | o país novo indeniza a metrópole como dívida | Haiti (1825; os empréstimos em cadeia só terminam em 1947); Indonésia (dívida da colônia assumida em 1949) |
| h | a metrópole indeniza os próprios colonos | França, lei de 1970; Guiné 1958 |
| i | indenização disfarçada de contrato de gestão ou de taxa sobre as vendas | Congo (SGM, 4,5 % das vendas desde 1967, depois 6 %); Zâmbia 1973 |
| j | compra a preço de mercado ou em bolsa | Índia nos anos 1950; Malásia (Guthrie, comprada na Bolsa de Londres em 1981) |
| k | lei que obriga o dono estrangeiro a diluir sua parte | Índia (FERA, 1973: até 40 %); Malásia (NEP, 1971) |
| l | devolução posterior aos donos | Uganda (lei de 1982); um caso isolado na Argélia (1998) |
| m | confisco com o nome de "bem vacante", depois que o dono sai | Argélia (decretos de março de 1963) |

**O que se repete:**
1. **Independência negociada: o dono estrangeiro fica de 5 a 30 anos.** A tomada vem depois de uma
   ruptura política, quase nunca na data da independência. Exemplos: Birmânia (15 anos), Congo
   (6,5 anos, depois do golpe), Indonésia (8 anos), Índia (26 a 30 anos) e Malásia (24 anos).
2. **Guerra com muitos colonos: eles saem em meses, e a terra é confiscada em menos de um ano.** A
   mina e o petróleo das empresas da metrópole demoram mais: o petróleo argelino ficou francês
   por 8,6 anos, e a Fria continuou estrangeira. A terra cai rápido; a mina, devagar.
3. **A garantia do tratado tem prazo, e o conflito vem quando ela vence.** No Zimbábue, a cláusula
   valia 10 anos e a tomada veio aos 20. Nas Filipinas, a paridade durou 28 anos. Em Évian, a
   garantia virou letra morta em 8 meses, porque os colonos já tinham saído.
4. **A terra dos colonos se resolve de três jeitos:**
   - a metrópole paga a compra (Irlanda, Quênia, Zimbábue nos anos 1980);
   - o país novo toma quando a garantia acaba (Zimbábue, 2000);
   - a metrópole indeniza os próprios colonos (França; Portugal ainda não, 50 anos depois).
5. **Quase toda estatização termina num acordo de soma fixa,** abaixo do pedido, pago em parcelas
   e com juro baixo. Leva de 2 anos (Suez) a 17 (Indonésia) ou 40 (Zimbábue, ainda não pago).
6. **A metrópole consegue o acordo com pressão:** tarifas (Irlanda), ameaça de cortar a ajuda
   (Argélia), dinheiro bloqueado (Egito), boicote de venda (o cobre do Congo). Sem pressão, o caso
   fica aberto (colônias portuguesas).
7. **Depois de perder a propriedade, o antigo dono continua recebendo parte do fluxo** pela
   indenização em forma de contrato (Congo, Zâmbia).

**A diferença importa?** Sim, por três motivos.
- O fluxo de remessa dura de 5 a 30 anos e sai do país novo para a ex-metrópole. Entregar tudo no
  dia da independência, como o jogo faz hoje, apaga esse fluxo.
- A estatização gera a memória e o prêmio de risco que o capital lê depois. Sem camada, não há o
  que estatizar, e o país novo não carrega nem a reputação nem o acordo de indenização.
- A terra e a fábrica têm destinos diferentes (regularidade 2). Uma regra única para as duas erra
  uma delas.

### Como cada desfecho entra no jogo

| | No jogo | Peça |
|---|---|---|
| a | camada da ex-metrópole com remessa | passo 3 (já existe) |
| b, g | `kept` = 0 e uma linha no livro de dívida (o país novo deve à ex-metrópole, ou a metrópole empresta para a compra) | `Debt` no acordo (já existe em `treaty_exec`) |
| c | estatização com pagamento: a camada passa ao Estado, a indenização vira linha no livro, e o prêmio de risco cai na parte paga | passo 4, ação nova |
| d | estatização sem pagamento: memória e prêmio de risco cheios; a ex-metrópole pode responder com o veto (C3) | passo 4 |
| e | garantia com prazo: estatizar antes do fim do prazo é quebra de tratado, como a cláusula `capital_protection` com fim | campo `guarantee_years` da cláusula |
| e (paridade) | o fundo da ex-metrópole é tratado como nacional por N anos (sem o prêmio da lei, e entra mesmo com a porta filtrada) | campo `parity_years` da cláusula |
| f | os colonos (os donos locais e as comunidades de fora) saem | depende das comunidades e da migração (thread da demografia); fica anotado |
| h | transferência do Tesouro da metrópole para a poupança dos colonos que voltam | junto com (f) |
| i | a camada vira contrato: o antigo dono recebe parte do lucro por N anos, e depois a planta passa ao Estado (`Handover::AtTerm`) | passo 4, como forma de pagamento de (c) |
| j | o fundo do país novo compra a camada pelo valor | passo 4, ação nova |
| k | a lei de capital ganha a parcela máxima do estrangeiro; ao mudar, as camadas acima dela são vendidas pelo valor | leis de contrato, passo 4 |
| l, m | (l) fica fora por ser raro; (m) é (d) depois de (f) | — |

### Padrão, por situação (decidido: C6a a C6e)

1. **C6a. Independência por acordo, sem cláusula:** como na regra da decisão 6. A ex-metrópole fica
   com os níveis privados não agrícolas, menos a parte dos donos locais, sem prazo e sem garantia.
   O que vem depois sai das leis do país novo: fechar o capital ou planificar a economia estatiza
   pela regra de (c) ou (d). Isso dá a regularidade 1 sem impor uma data.
2. **C6b. Independência por acordo, com a cláusula `ColonialPlants`:**
   - `kept`: a parte da ex-metrópole, de 0 a 1;
   - `guarantee_years`: o prazo da garantia (e);
   - `parity_years`: o prazo da paridade (e);
   - com `kept` = 0, uma cláusula `Debt` no mesmo acordo faz a compra (b) ou a indenização (g).
3. **C6c. Independência por revolta, sem acordo.** Aqui a história mudou a proposta anterior, que
   era "nenhuma camada".
   - **Fábricas e minas:** a camada nasce como no acordo, mas sem garantia. A propriedade não some
     na data; quem a toma é o país novo, pelas suas leis. Se ele nasce com o capital fechado ou a
     economia planificada, estatiza na hora, sem pagamento, com memória e prêmio de risco (d).
   - **Terra:** sai da camada (regularidade 2). Fica com os donos locais da região, e a saída
     deles depende das comunidades (f).
4. **C6d. Terra agrícola, em qualquer situação:** fora das camadas. O dono é quem mora na região (o
   colono, no jogo um proprietário local). A compra financiada pela metrópole (b) entra como
   cláusula `Debt` do acordo quando a saída dos colonos (f) existir.
5. **C6e. Acordo de indenização posterior:** um tratado com cláusula `Debt` entre o país que
   estatizou e o antigo dono reduz o prêmio de risco na proporção do que foi **de fato pago**
   (regularidade 5). A pressão da regularidade 6 é o veto (C3) e, depois, a influência.

### Renegociar e não cumprir (C6e)

O dono lembrou que a dívida de indenização precisa poder ser renegociada e que os tratados podem
não ser cumpridos. As duas coisas já têm regra geral no thread dos tratados, que é o dono do livro
de dívida e de `clauses.ron` (`treaties.pt-BR.md`, seção 6, graus de calote, e seção 9). Aqui elas
só ganham o que é próprio do capital.

**Renegociar.** A indenização é uma linha do livro de dívida como qualquer outra. A revisão que o
`treaty_exec` já executa (`revise_debt`: prazo, juro, parte adiável, perdão parcial; só o credor dá)
vale para ela sem regra nova.
- **O prêmio de risco lê o pago, não o prometido.** Cada estatização na memória guarda o valor
  tomado. O livro guarda, em cada linha, o que foi de fato pago (`paid`) e o que uma revisão
  perdoou (`forgiven`), ao lado do que falta (`principal`) e do atraso (`arrears`). Isso vem do
  thread dos tratados, com o degrau de save.
  - A parte do prêmio que cai é `pago / tomado`, com o pago lido da linha da indenização entre os
    dois países.
  - Uma moratória congela a queda, porque não há pagamento.
  - O perdão parcial reduz a dívida mas não soma ao pago: o prêmio da parte perdoada fica.
  - Os tratados dão também `treaty::indemnity_paid_share` = `paid / (paid + principal + arrears +
    forgiven)`, a parcela paga do que foi acordado, que a tela mostra.
- Isso repete o caso da Indonésia: o acordo de 1966 fixou uma soma abaixo do pedido, paga em 30
  parcelas a 1 %. O capital olha o que entra, não o tratado.

**Não cumprir.** Qualquer das partes pode deixar de cumprir. A quebra é o teste mensal falhar,
como na seção 9 dos tratados, e custa pela regra geral:
- registro no acordo;
- suspensão recíproca: o lado prejudicado pode suspender o que dava em troca;
- causa medida pelo valor da cláusula quebrada;
- reputação do país que quebrou, que sobe com cada quebra e cai 10 % ao ano.

No capital, a quebra custa também:

| Quem quebra | Como | Custo próprio do capital |
|---|---|---|
| país novo | para de pagar a indenização (atraso, calote parcial, repúdio) | a memória de expropriação volta a pesar na parte não paga; a ex-metrópole pode aplicar o veto (C3) sem quebrar nada, por suspensão recíproca |
| país novo | estatiza dentro de `guarantee_years` | expropriação sem pagamento com memória e prêmio cheios, mais quebra da garantia (causa e reputação) |
| país novo | veta o fundo da ex-metrópole, ou o dilui à força, dentro de `parity_years` (ver abaixo) | quebra da paridade: causa e reputação; a ex-metrópole pode vetar o capital entre os dois sem quebrar, por suspensão recíproca |
| ex-metrópole | com paridade recíproca (como a do acordo Laurel-Langley de 1955 nas Filipinas), não trata o fundo do país novo como nacional | quebra da paridade dela: causa e reputação; o país novo pode suspender a garantia e a indenização em troca, sem quebrar |

**A IA decide pela mesma conta dos tratados:** quebra quando o valor de quebrar passa o custo
medido (causa, reputação, suspensão recíproca e, aqui, o prêmio de risco que o próprio país
passará a pagar ao capital de todos). A tela mostra a conta à vítima.

**Testes de jogo:**
1. **Renegociação.** O país estatiza 100 de capital da ex-metrópole e assina uma indenização de 60
   em 10 parcelas. Depois de pagar 30, o prêmio de risco é o de 70 % tomados sem pagar.
   - O credor dá moratória de 3 anos: o prêmio não cai nesses 3 anos e não é quebra.
   - O credor perdoa 20: a dívida fica em 10, e o prêmio continua sendo o de 70 %.
   - Pagos os 10 restantes, o prêmio é o de 60 % tomados sem pagar, decaindo pela meia-vida
     como sempre.
2. **Calote na indenização.** O mesmo país para de pagar:
   - a linha vai para atraso e depois para calote, pela regra do livro;
   - cada parcela não paga é quebra com a ex-metrópole;
   - a reputação dele sobe pelo valor não pago;
   - a ex-metrópole ganha causa e pode vetar o capital entre os dois sem quebra própria.
3. **Estatização dentro da garantia.** Independência com `guarantee_years` = 10; o país novo fecha
   o capital no ano 6:
   - as camadas viram do Estado sem pagamento;
   - a memória e o prêmio são cheios;
   - a garantia quebra: causa e reputação.
   - No ano 11, o mesmo ato é só estatização, sem quebra de tratado.
4. **Paridade não cumprida.** Com `parity_years` = 20:
   - se o país novo filtra a lei de capital no ano 5, o fundo da ex-metrópole continua com a
     porta aberta e não há quebra;
   - se o país novo veta a ex-metrópole no ano 5, é quebra da paridade, com causa da ex-metrópole,
     reputação do país novo e o direito dela de vetar de volta sem quebrar;
   - com a paridade recíproca, se a ex-metrópole veta o país novo no ano 5, é quebra dela, e o
     país novo pode suspender a indenização sem que isso conte como quebra.
5. **Sem quebra, nada muda.** Um acordo cumprido até o fim não deixa registro de quebra, e o prêmio
   segue só a memória das estatizações e o que foi pago.

**Como entra no catálogo dos tratados** (combinado com o thread dos tratados):
- **`ColonialPlants { kept, guarantee_years, parity_years }` é de execução única.** Reparte a
  propriedade das fábricas logo depois do território, no mesmo lote da `Debt` em `treaty_exec`.
  Na assinatura, ela gera duas cláusulas contínuas com fim, uma para cada teste:
  - **a garantia é a `capital_protection` que já existe:** o país novo dá, a ex-metrópole recebe,
    com `until` = assinatura + `guarantee_years`. O teste mensal dela é "expropriação sem pagamento
    = quebra", e é aí que cai estatizar dentro do prazo;
  - **a paridade é a cláusula nova `capital_parity`:** o país novo dá, a ex-metrópole recebe, com
    `until` = assinatura + `parity_years`. Com a paridade recíproca, cada lado dá uma.
- **O que é "tratado como nacional"** é o que o sistema de capital mede para o teste mensal da
  `capital_parity`. Enquanto a cláusula vigora, o fundo de quem recebe deve ter, no país de quem
  dá:
  - **a porta aberta:** `Openness::OPEN` para esse dono, qualquer que seja a lei de capital em
    vigor. Não entra o prêmio da lei, e não há parcela máxima, prazo nem transferência;
  - **nenhum veto:** nenhum `SetCapitalEmbargo` de quem dá contra quem recebe;
  - **nenhuma diluição forçada:** as camadas desse dono ficam fora da venda obrigatória quando a
    lei baixa a parcela máxima (desfecho k).

  O sistema de capital publica, a cada mês, uma função `parity_kept(world, giver, receiver) ->
  bool` com essas três condições. O teste da cláusula a lê, e a quebra passa pela regra única
  (`treaty::breach`, com preço pelo tamanho da obrigação). Enquanto a cláusula vigora, o próprio
  sistema de capital já aplica a porta aberta a esse dono. Por isso a quebra só acontece por ato
  de quem dá: o veto, ou uma diluição que não isenta esse dono.
- **Custo próprio do capital:** a memória de expropriação e o veto (C3) são aplicados por este
  sistema, lendo o registro de quebra.
- **Ordem:** as duas cláusulas entram no PR das cláusulas novas (promessa, embargo,
  `ColonialPlants`), depois do PR da negociação e da quebra, que traz `breach` e `reputation`. Até a
  estatização e a lei de capital estarem no tick, elas nascem dormentes (`front: ForeignCapital`).
  Os testes de jogo 1 a 4 são escritos nesse PR, contra o contrato deste sistema no `main`.

O livro, a revisão, os graus de calote, a reputação e a suspensão recíproca já são do thread dos
tratados.

### Testes

- **Acordo sem cláusula:** a colônia sem capitalistas próprios nasce com a camada da ex-metrópole
  em todas as fábricas privadas não agrícolas, e a remessa começa na semana seguinte.
- **Cláusula:**
  - `kept` = 0 com `Debt` dá zero camada e uma linha no livro;
  - `guarantee_years` = 10 torna quebra de tratado estatizar no ano 9, e não no ano 11.
- **Revolta:** com o capital fechado ao nascer, a camada vira estatização no mesmo dia, com
  memória e prêmio; com o capital aberto, a camada fica.
- **Antes de qualquer independência:** o hash é o da `main`.

### Fontes

Abertas, todas lidas. As marcadas com "trecho" só foram vistas no resultado da busca, porque a
página bloqueou o acesso.

- **Índia:**
  - Khanna e Palepu, NBER 2005: https://www.nber.org/system/files/chapters/c10272/c10272.pdf
  - FERA 1973 (ORF): https://www.orfonline.org/expert-speak/43065-70-policies-foreign-exchange-regulation-act-1973
- **Indonésia:**
  - Lei 86/1958: https://pasal.id/peraturan/uu/uu-no-86-tahun-1958
  - Tratado de 1966: https://wetten.overheid.nl/BWBV0004205
  - Mesa-Redonda (Wikipédia, que cita Kahin 1961): https://en.wikipedia.org/wiki/Dutch%E2%80%93Indonesian_Round_Table_Conference
- **Argélia:**
  - Évian: https://mjp.univ-perp.fr/france/1962-1903evian.htm
  - Decreto 63-88: https://archive.gazettes.africa/archive/dz/1963/dz-government-gazette-dated-1963-03-26-no-16.pdf
  - Saída dos colonos: https://refugeehistory.org/blog/2019/9/17/victims-of-decolonisation-the-french-settlers-of-algeria
  - Petróleo, 1971: https://www.larousse.fr/archives/journaux_annee/1972/115/afrique
- **Congo e Zâmbia:**
  - NRGI, *Copper Giants*: https://resourcegovernance.org/sites/default/files/nrgi_NMC_English.pdf
  - Lei Bakajika: https://www.stanleyville.be/loi_bakajika.html
- **Egito:**
  - FRUS: https://history.state.gov/historicaldocuments/frus1955-57v16/d1
  - Hansard 1958: https://api.parliament.uk/historic-hansard/written-answers/1958/may/05/suez-canal-company-and-egypt-agreement-1
  - Hansard 1959: https://api.parliament.uk/historic-hansard/commons/1959/mar/16/anglo-egyptian-financial-agreement
- **Quênia:**
  - Hansard 1962: https://api.parliament.uk/historic-hansard/written_answers/1962/dec/18/land-settlement
  - Hansard 1970: https://api.parliament.uk/historic-hansard/written_answers/1970/dec/18/kenya
- **Zimbábue:**
  - HRW 2002: https://hrw.org/reports/2002/zimbabwe/ZimLand0302-02.htm
  - ISS 2020: https://issafrica.org/iss-today/zimbabwes-unaffordable-billion-dollar-land-deal
- **Filipinas:**
  - Quasha, 1972: https://lawphil.net/judjuris/juri1972/aug1972/gr_l_30299_1972.html
  - Bell Trade Act (Wikipédia, que cita Shalom 1980): https://en.wikipedia.org/wiki/Bell_Trade_Act
- **Haiti** (Wikipédia, que cita Brière): https://en.wikipedia.org/wiki/Haitian_independence_debt
- **Irlanda:**
  - Acordo de 1938: https://www.difp.ie/docs/1938/British-Irish-tripartite-agreement-on-trade-finance-and-defence/2321.htm
  - Guerra tarifária: https://en.wikipedia.org/wiki/Anglo-Irish_trade_war
- **Uganda** (IRB Canadá, 1990): https://www.ecoi.net/de/dokument/197460
- **Malásia:** https://www.ehm.my/publications/articles/imperial-icons-to-malaysian-flagships-the-fall-of-british-business-in-malaysia
- **Guiné** (Rivière): https://webguine.site/bibliotheque/sociology/riviere/mobilization_people/chap3.html
- **Birmânia:** https://www.encyclopedia.com/social-sciences-and-law/economics-business-and-labor/businesses-and-occupations/burmah-castrol-plc
- **Angola e Moçambique:** https://observador.pt/2025/01/29/maioria-dos-partidos-quer-resolver-pedidos-dos-espoliados-das-ex-colonias-portuguesas/

**Sem fonte, ou só em trecho de busca:**
- datas das guerras do Mau Mau, da Irlanda e de Angola e Moçambique;
- o destino dos ativos americanos nas Filipinas depois de 1974;
- os valores pagos à Esso, à Caltex e à Burmah Shell (este último só em trecho);
- a devolução em massa em Uganda nos anos 1990;
- a indenização belga de 1974 no Congo (só numa compilação sem autor);
- o dia de fevereiro de 1971 no petróleo argelino e a lei francesa 70-632 (só em trecho).

## 8. O fluxo no tick (passo 3)

O que entrou, e onde cada parte do desenho ficou para depois.

- **Investimento mensal** (`econ::monthly::abroad`, no fim de `economy-investment`):
  - **Sobra para fora:** o fundo só manda para fora o que sobrou depois de esgotar a lista de casa.
    Se o teto de obras do mês (`MAX_BUILDS`) parou a lista de casa, a sobra para fora é zero: o
    fundo tem obra esperando em casa para o mês seguinte. Sem essa regra, a primeira rodada punha
    China e Índia entre os maiores donos de fábrica no exterior, só porque o teto deixava dinheiro
    parado no fundo deles.
  - **Lugares:** os tipos de edifício que o país de origem roda cheios (sem fazenda, serviço
    público nem trabalho informal), com o método da maior planta dele, nos 4 estados de cada país
    aberto com mais mãos ociosas. A mina respeita a jazida.
  - **Mãos para ocupar a fábrica:** o lugar só entra com as mãos ociosas do estado (camponeses,
    trabalhadores sem emprego e informais), menos as que as obras já na fila vão contratar
    quando terminarem. A fila chegava a se acumular em estados pequenos demais para ocupá-la.
  - **Salário com piso:** o retorno esperado usa o salário de mercado do país quando há leitura
    (pelo menos 10 mil empregados, `WAGE_READING_HANDS`). Sem leitura, usa o menor salário entre
    os países que têm uma (`site_wages`). Os microestados liam salário perto de zero, o que dava
    custo de trabalho zero e retorno máximo.
  - **Segunda trava, o teto de absorção:** um país recebe por ano no máximo 10 % do PIB do ano
    anterior (`MAX_INFLOW`), contando o reinvestido. O valor é o percentil 90 de `fdi.csv`.
    A primeira trava, a das mãos, tira a causa; esta segura o que sobra.
  - **Quantos lugares:** cada fundo olha os 8 tipos que o país mais tem entre os que roda cheios
    (`ABROAD_KINDS`); as firmas vão para fora nos ramos que lideram em casa. Os lugares que não
    batem o retorno de casa saem antes da repartição. Isso limita o custo de CPU.
  - **Repartição:** `foreign_capital::allocate`, contra o retorno mínimo da origem (`hurdle`).
    Cada lugar recebe os níveis inteiros que o dinheiro paga, e as mãos ociosas de cada estado
    se gastam na ordem dos fundos. As sobras pequenas vão, um nível por vez, aos lugares de maior
    peso.
  - **Pagamento:** o fundo da origem paga ao fundo do país de destino o custo do nível no ato. A
    obra entra na fila do país de destino e é paga por ele à medida que os construtores entregam.
    A obra paga de fora fica em `ForeignState::building` e vira camada quando termina.
- **Remessa semanal** (`econ::week::settle_region`): a parte estrangeira do lucro positivo de
  cada planta (`ForeignState::owners_in`, já descontado o que o contrato passou ao sócio) não
  entra na divisão de casa.
  - **Parcela remetida:** 60 % vão para o fundo do dono.
  - **Parcela reinvestida:** 40 % ficam no fundo do país de destino, como crédito do dono
    (`ForeignState::retained`, `foreign_capital::REINVESTED`).
  - O resto do lucro se divide como em casa. O prejuízo fica no país de destino, como manda
    `foreign_capital::remittance`. O PIB continua do país de destino.
- **O lucro reinvestido** (pedido do orquestrador: "lucro reinvestido no destino é parte grande do
  investimento direto").
  - **Como é na vida real:** cerca de um terço do lucro do investimento direto no mundo foi
    reinvestido em 2005–2011, e 49 % nas economias em desenvolvimento em 2011 (UNCTAD, *World
    Investment Report 2013*, fig. I.30, https://unctad.org/system/files/official-document/wir2013_en.pdf).
    Nas filiais de empresas americanas, foi de 0,55 a 0,66 em 2000–2003 (BEA, *Survey of Current
    Business*: setembro de 2002, tabela 6, https://apps.bea.gov/scb/pdf/2002/09September/0902USDIA.pdf;
    setembro de 2006, tabela 7, https://apps.bea.gov/scb/pdf/2006/09September/0906_USDIA_WEB.pdf).
    O valor de desenho é 0,40, dentro dessa faixa.
  - **A parcela varia com choques:** cai para cerca de 20 % numa crise (2008) e fica negativa
    numa anistia fiscal à repatriação: −48 % das filiais americanas em 2018 (BEA, *Survey*, agosto
    de 2019, https://apps.bea.gov/scb/2019/08-august/pdf/0819-direct-investment-positions.pdf).
    Isso fica para o equilíbrio.
  - **A diferença importa:** sem ela, a filial nunca cresce com o próprio lucro, e o país de destino
    vê sair todo mês um lucro que na vida real em boa parte ficava lá.
  - **Como entra no jogo:**
    - o crédito reinvestido paga primeiro, no mês seguinte, níveis inteiros nos lugares desse país
      que batem o retorno de casa do dono, sem transferência, porque o dinheiro já está no fundo de
      lá;
    - o que não acha obra volta para casa aos poucos, 8,3 % ao mês (`RETAINED_RELEASE`), cerca de
      um ano;
    - enquanto espera, o dinheiro está no fundo do país de destino, que pode usá-lo nas suas
      obras, como um depósito.
  - **Fonte para a China:** não achei.
- **Coerência com as plantas:**
  - fechamento por prejuízo (mensal) e depreciação (anual) chamam `plant_shrank`;
  - a operação de fronteira chama `border_changed`.
- **Ficou para depois:**
  - **Abertura pela lei:** sai de `foreign_investment` (`Openness::from_pull`). Fechada no valor
    da lei fechada ou abaixo; acima disso, dono estrangeiro pode ter a planta inteira, sem prazo
    nem transferência. Prazo, parcela do sócio e transferência entram com as leis de contrato
    (empresa mista, zonas de exportação), no passo 4.
  - **Produtividade:** a planta estrangeira roda com a produtividade do país de destino. A técnica
    do dono chega com a decisão C5, no passo 4.
  - **Relação e diáspora:** zero até a influência entrar no tick. O frete é a tarifa da origem.
  - **Veto** `SetCapitalEmbargo` (C3): passo 4.
  - **Reconhecimento:** ainda não é estado do mundo (os tratados não estão no tick). É dependência
    anotada.
- **Testes** (`tests/foreign_flow.rs`):
  - um mês de investimento move dinheiro só entre fundos: a soma mundial dos fundos é a mesma
    antes e depois, e algum fundo perde enquanto outro ganha;
  - toda obra paga de fora está na fila do país de destino, e nenhuma camada passa da planta;
  - uma semana com uma camada inteira põe 60 % do lucro da planta no fundo do dono e 40 % no
    crédito dele no país de destino. O que o dono ganha é o que o resto do mundo deixa de ter
    (fundos, tesouros e poupança), com diferença de no máximo um milésimo, que vem do
    arredondamento;
  - com a lei fechada em todos os países por três anos, o estado estrangeiro fica vazio e, por
    isso, fora do hash.
- **Primeira olhada** (10 anos, semente 7, sem calibrar; decisão de 2026-11-17: funcionalidade
  antes de equilíbrio):
  - em 1935, 16,3 mil níveis estrangeiros, 2,4 % de todos (com a parcela reinvestida; eram 2,1 %
    sem ela);
  - maiores donos: EUA, Alemanha, China e Itália;
  - maiores destinos: Portugal (17 % dos níveis de lá), Espanha, China, Holanda, Raj e Turquia;
  - tem coisa fora do lugar: a Alemanha como grande dona nos anos 30, e Portugal e Irlanda como
    destinos acima da Argentina. Isso fica anotado como dependência, não como meta: o estoque de
    1925 está zerado (C2), e relação, diáspora e técnica do dono ainda são zero. O passo 5
    julga pela conservação, pela direção (o capital vai de onde sobra, com técnica alta, para
    onde o salário é baixo e a porta está aberta) e pelos agregados contra `fdi.csv`, sem
    calibrar país por país (o equilíbrio fino vem depois da fase 6).

## 9. Ligar o capital no perfil cheio: o estudo da RD1 (rascunho, 2026-12-04)

Estado: **rascunho**, com o padrão sem mudança (`foreign_flow` e `capital_brake` desligadas). É a
etapa "ligar as regras juntas" (RD1, decisão do dono de 2026-12-03). Ela refaz o estudo do PR
#174, fechado, sobre o `main` `39dffe86`, agora no perfil cheio de 65 chaves
(`performance.pt-BR.md`).

### O que entra no código

- **O freio do passo 5 vira a chave `capital_brake`** (desligada; precisa de `foreign_flow`). O
  fundo manda para fora no máximo `ABROAD_CAP_BRAKED` (0,2 do que sobrou em casa no mês, contra
  0,5). O país recebe no máximo `MAX_INFLOW_BRAKED` (2 % do PIB do ano anterior, contra 10 %). E
  o estado cujo espaço do mês não cabe um nível do tipo não é destino desse tipo no mês. Os
  valores são os do #174, calibrados lá em rodadas de 60 anos contra `fdi.csv`.
- **O custo agrupado do #174 vale sempre que `foreign_flow` está ligada.** O retorno de um sítio
  só depende do fundo pelo tipo, pelo método do país e pela tarifa dele, então os sítios são
  pesados uma vez por grupo e cada fundo fica com os que batem o seu retorno em casa.
  - **A conta e a ordem são as mesmas de antes.** No perfil cheio com `foreign_flow`, 10 anos,
    o hash é `b24ffda2` com o binário do `main` e com o deste ramo.
- **O bench grava três séries novas por país** em `--history-out`. Elas só servem à leitura e
  não mudam o hash: `debt_abroad` (a dívida do governo no exterior, em moeda própria e
  estrangeira, sobre o PIB), `foreign_assets` (o que os poupadores emprestaram a outros Estados,
  sobre o PIB) e `defaults` (quantos calotes o país deu).
- **`tools/bench/fdi_compare.py`** (do #174) compara o fluxo da rodada com `fdi.csv`.

### As rodadas

São três rodadas de 101 anos com 2 threads, sobre o mesmo binário (`study/capital-flow-on`), as
três no perfil cheio:
- **cheio:** as 65 chaves;
- **fluxo:** as 65 chaves mais `foreign_flow`;
- **freio:** as 65 chaves mais `foreign_flow` e `capital_brake`.

O resultado de cada rodada (hash, séries, placar) vem das rodadas paralelas, em
`target/cap/{full,flow,brake}/`. A CPU vem de uma segunda passada, uma rodada depois da outra,
com carga entre 2 e 3, em `target/cap/cpu-{full,brake,flow}/`.

| perfil | hash de 101 anos | CPU (usuário) | simulação | `economy-investment` por mês | `economy-week` por semana |
|---|---|---|---|---|---|
| cheio | `b69a83dc` (o de referência) | 363 s | 161,5 s | 6,7 ms | 17,4 ms |
| freio | `e8ca35f2` | 387 s (+6,7 %) | 173,1 s (+7,2 %) | 10,2 ms | 18,4 ms |
| fluxo | `a81bb259` | 402 s (+10,6 %) | 179,4 s (+11,1 %) | 11,8 ms | 19,2 ms |

- **Por década**, em segundos de parede, de 1935 a 2025:
  - cheio: 13,5 a 17,3;
  - freio: 13,9 a 18,8;
  - fluxo: 14,0 a 20,0.
  O custo cresce devagar com o estoque estrangeiro, sem salto.
- **Determinismo:** salvar em 1975 e recarregar dá o mesmo hash nas três rodadas. O freio em 10
  anos passa no `--check-determinism` (o mesmo hash com outro número de threads), hash
  `53e0dfcc`.
- **Os 10 anos do perfil padrão não mudam:** hash `71d55cda`, data root
  `/home/usernanni/Projects/bf-wt-fn4` (data hash `a72bc4b80802c18e`).

### Fluxo e estoque

O fluxo é a entrada do ano sobre o PIB, mundo, em % (`fdi_compare.py`; a referência é a média de
`fdi.csv` ponderada pelo PIB do jogo):

| | 1935 | 1955 | 1975 | 1985 | 1995 | 2005 | 2015 |
|---|---|---|---|---|---|---|---|
| fluxo | 1,59 | 1,45 | 3,08 | 2,53 | 2,86 | 4,21 | 2,98 |
| freio | 1,03 | 0,60 | 0,88 | 1,27 | 1,37 | 1,29 | 1,08 |
| referência | — | — | 0,4 a 0,5 | 0,5 a 0,6 | 1,4 a 1,5 | 3,9 a 4,7 | 3,7 a 4,0 |

- **O freio acerta a ordem de grandeza até 1995 e fica abaixo depois de 2000.** A referência
  depois de 2000 carrega o dinheiro de passagem dos centros financeiros (Países Baixos com 30 % e
  48 % do PIB em 2005 e 2015), que o jogo não tem.
- **Com o freio, o fluxo é plano:** a maioria dos países recebe de 0,5 % a 2 % do PIB em toda
  década, e o teto de 2 % segura a maior parte. Só Canadá, Austrália, México e Alemanha ficam
  perto de zero ou abaixo em algumas décadas. Não há a diferença entre quem abre e quem fecha que
  a referência tem: o Japão recebe de 0,7 % a 2,0 % do PIB de 1975 a 2015, contra 0,0 % a 0,1 %
  na referência. A China e a URSS recebem o século inteiro, porque a lei de capital delas nunca
  fecha no jogo (dependência já anotada no #174).
- **O estoque recebido no fim, com o freio, sobre o PIB:** EUA 36 %, Reino Unido 35 %, Alemanha
  11 %, Japão 57 %, China 119 %, Raj 159 %, Brasil 143 %, Argentina 221 %. O estoque é medido
  pelo custo de um nível no destino, e o capital de um nível passa do valor que ele produz num
  ano. Por isso ele não se compara direto com o estoque de investimento direto do Banco Mundial.
  Mesmo assim, 1 a 2 vezes o PIB nos países pobres é alto (conta minha, sem referência
  conferida).

### Dívida externa e calote

- **A dívida do governo no exterior fica perto de zero em todos os perfis.** Nos países grandes
  ela é de 0 % do PIB em 1955, 1985 e 2025. As exceções são o México e a Turquia em 1955:
  - México: 14 % (cheio), 28 % (fluxo), 16 % (freio);
  - Turquia: 17 %, 9 % e 8 %.
  Em 2025, nenhum dos dois passa de 2 %.
- **O motivo:** `foreign_flow` só move fábricas. A compra de título por estrangeiro e o crédito
  entre países ficam com `capital_follows_rate` (precisa de `payments_settle`), que não está no
  perfil cheio.
- **Calotes até 2025, no mundo:** 293 (cheio), 225 (fluxo), 224 (freio). O México soma 53, 1 e
  10. Quase todos os outros são microestados.

### Crises e confiança (C3)

Pânicos (`PANIC`) e corridas (`RUN`) que começam, contados das linhas `confidence` da saída:

| | pânicos | corridas | grandes países de 1928 a 1931 |
|---|---|---|---|
| cheio | 97 | 93 | nenhum (Mônaco e Arábia Saudita) |
| fluxo | 101 | 92 | nenhum (Danzig, Irlanda, Kuwait, Arábia Saudita) |
| freio | 106 | 92 | nenhum (Danzig, Arábia Saudita) |

- **A confiança reage, mas não ao capital estrangeiro.** As três rodadas têm a mesma onda de
  pânicos nos anos 1940, que pega quase todos os grandes países de 1941 a 1950. O capital só
  muda as datas.
- **A Depressão não acontece em nenhuma das três.** Na janela de 1928 a 1931 nenhum país grande
  entra em pânico.
- **O contágio da C3 não lê as fábricas estrangeiras.** Ele passa pela dívida entre países
  (`confidence::links`, que lê `econ::capital`, o estado de `capital_follows_rate`). Com só
  `foreign_flow`, o dono de uma fábrica no exterior não sente o pânico do país onde ela está.

### PIB e placar de 1925 a 2025

Mundo, PIB em trilhões de dólares de 2011, simulado (placar `tools/history/scorecard.py`, em
`target/cap/*/score/`). As duas últimas colunas são o erro logarítmico médio do PIB por
habitante e a correlação de postos dele em 2025:

| | 1955 | 1975 | 1995 | 2015 | 2025 (PIB 2022) | erro log. PIB pc 2025 | correlação 2025 |
|---|---|---|---|---|---|---|---|
| cheio | 15,4 | 28,3 | 47,0 | 74,0 | 85,9 | 0,85 | 0,56 |
| fluxo | 16,1 | 34,7 | 62,0 | 87,5 | 96,3 | 1,24 | 0,45 |
| freio | 16,2 | 30,6 | 56,8 | 87,1 | 95,4 | 1,09 | 0,53 |
| real | 10,9 | 26,8 | 50,0 | 109,3 | 133,4 | — | — |

- **O PIB do mundo fica mais perto do real; a distribuição entre países fica pior.** O erro do
  PIB por habitante sobe de 0,85 para 1,09 com o freio. A causa "convergência" do placar sobe de
  1,29 para 1,68. "Sem ciclo nem guerra" fica em 0,48 a 0,53.
- **O capital vai para a África e o Sudeste Asiático, não para o Leste Asiático.** Parcelas do
  PIB do mundo em 2025, cheio / freio / real:
  - África subsaariana: 7 % / 13 % / 3 %;
  - Sudeste Asiático: 6 % / 11 % / 6 %;
  - Leste Asiático: 11 % / 7 % / 27 %.
- **Os destinos com mais estoque perdem PIB no fim do século.** Com o freio, o PIB de 2025
  contra o da rodada cheia: Argentina −90 %, Brasil −81 %, Raj −73 %. O PIB do dono sobe: Reino
  Unido +135 %, França +91 %, EUA +77 %. Na Argentina e no Brasil o PIB para de subir em 2005, com o
  estoque estrangeiro em 0,6 e 0,7 vez o PIB, e cai depois.
- **É uma rodada por perfil.** Com a guerra ligada, a trajetória de cada país é caótica, e o
  estudo não tem a faixa de ruído de várias sementes (`tools/bench/band.py`). O mundo e as
  regiões são a leitura firme; país por país é indício.

### O que falta para ligar o capital por padrão

Em ordem; o que não é medida é conta minha.

1. **Entender por que o destino perde PIB quando o estoque estrangeiro cresce.** Os candidatos, nenhum
   medido:
   - a remessa semanal de 60 % do lucro, que sai do país;
   - a fábrica estrangeira que tira mão de obra e mercado da nacional;
   - o calote ou a crise que a remessa provoca.
   É a condição para ligar: a regra não pode fazer o país que recebe investimento empobrecer.
2. **Fechar a porta onde a história fechou.** A China de 1949 e a URSS não fecham a lei de
   capital no jogo. Sem isso, os dois maiores destinos fechados do século recebem o tempo todo.
   Isso é dependência da política e da fase 7 (regime), não do capital.
3. **O fluxo plano.** Com o teto de 2 % segurando quase todo país, a diferença entre os destinos
   sai do teto, não do retorno. A correção é calibração para a fila de equilíbrio. Os candidatos
   são relação e diáspora (hoje zero, esperam a influência no tick) e o prêmio de risco pela
   confiança.
4. **Ligar junto `capital_follows_rate`** (com `payments_settle`). Sem ela não há dívida externa
   privada nem contágio da C3 entre países, e as crises de dívida (1931, 1982, 1997) não têm por
   onde passar. É o próximo estudo da RD1.
5. **Uma faixa de ruído do perfil cheio** (8 sementes), para julgar país por país.
6. **O custo cabe:** +3,4 ms por mês no `economy-investment` e +7 % na simulação de 101 anos com
   o freio.

## 10. Por que o destino do capital perde PIB (estudo da RD1, 2026-12-04)

O padrão não muda. Os diagnósticos não são regra de jogo: só o `bf-bench --capital-diag` os
passa à simulação, por `game::schedule_with_diag`. O jogo usa `game::schedule`, sem nenhum
diagnóstico, e nada no `bf-sim` os lê do ambiente, das regras ou do save.

A seção 9 mostrou que, com `foreign_flow` e `capital_brake`, os destinos com mais estoque
estrangeiro param de crescer em 2005 e caem depois. Esta seção mede a causa.

### Como se mede

- **Perfil:** cheio (65 chaves) com `foreign_flow` e `capital_brake`, 101 anos, 2 threads,
  contra o mesmo perfil sem o capital.
- **Diagnósticos** (`foreign_capital::CapitalDiag`, pela opção `--capital-diag remit,crowd,…`
  do `bf-bench`; sem a opção, nada muda):

| diagnóstico | o que desliga |
|---|---|
| `remit` | o dono estrangeiro não leva nada do lucro; o lucro se divide como o de uma fábrica nacional |
| `crowd` | o construtor nacional não enxerga os níveis e as obras estrangeiras quando julga se um tipo está cheio e quantos níveis o estado tem |
| `default` | a dívida privada (C2) não cai sobre os níveis fechados (o calote privado da C3) |
| `norelease` | o lucro reinvestido que não vira obra nunca volta para casa |
| `cap` | a remessa de cada destino vai até 3 % do PIB dele por ano; o resto fica lá, sem voltar (valor de desenho do diagnóstico) |
| `homepayout` | o que chega ao dono vai como um lucro nacional: 75 % (`PAYOUT`) para os capitalistas do país dele, o resto para o fundo |
| `localpayout` | a parte dos donos (75 %) do lucro da fábrica estrangeira fica com os capitalistas do destino; o dono estrangeiro leva só os 25 % que, em casa, iriam para o fundo |

  Também entram duas regras que já existem: `payments_settle` (o comércio e os pagamentos passam
  pelo fundo e pela reserva) e `foreign_contract` (o contrato passa a fábrica ao sócio local).
- **Três amostras:**
  - a rodada sem perturbação;
  - `BF_PERTURB_SIGNED=1` e `BF_PERTURB_SIGNED=2`: cada fundo de investimento 3 por mil maior
    ou menor, com o sinal sorteado por país, a faixa de `docs/history.pt-BR.md`.
- **Comparação:** o PIB de cada diagnóstico é comparado com o da rodada sem capital da mesma
  amostra.
- **Ruído do par principal:** a rodada sem capital varia 1 % a 5 % entre as amostras na
  Argentina, no Brasil, no Raj, no Reino Unido e na França. Nos EUA varia 316 %, por isso eles
  ficam fora da leitura.
- **Neutralidade:** sem a variável, o freio em 10 anos dá o mesmo hash, `53e0dfcc`, e o perfil
  padrão também, `71d55cda`.
- **Onde estão as saídas:** `target/cap/d/<diagnóstico>-<amostra>/` no worktree `bf-wt-fn4`.
  `target/cap/analyse.py` faz a leitura.

### Resultado

PIB de 2025 contra a rodada sem capital da mesma amostra: a média das três amostras e, entre
parênteses, a menor e a maior. O PIB do mundo é a soma do PIB dos países em unidades de
referência. Sem capital, ele é de 84 a 95 trilhões; sem capital e com `payments_settle`, de 80 a
81 trilhões.

| rodada | Argentina | Brasil | Raj | Reino Unido | PIB do mundo 2025 |
|---|---|---|---|---|---|
| freio (`foreign_flow` e `capital_brake`) | −88 % (−92 a −82) | −84 % (−86 a −81) | −76 % (−78 a −73) | +78 % (+44 a +135) | 80 a 99 |
| freio, `remit` | +33 % (+4 a +49) | +70 % (+65 a +79) | +84 % (+82 a +85) | +1 % (−1 a +3) | 118 a 120 |
| freio, `crowd` | −85 % (−88 a −80) | −84 % (−86 a −82) | −78 % (−80 a −75) | +38 % (+35 a +43) | 68 a 77 |
| freio, `default` | −80 % (−85 a −75) | −79 % (−81 a −76) | −75 % (−79 a −72) | +31 % (+16 a +44) | 74 a 77 |
| freio, `norelease` | −79 % (−80 a −79) | −78 % (−82 a −74) | −77 % (−79 a −75) | +77 % (+72 a +84) | 81 a 86 |
| freio, `cap` | −83 % (−86 a −81) | −83 % (−85 a −80) | −74 % (−79 a −66) | −17 % (−19 a −15) | 57 a 68 |
| freio, `homepayout` | −88 % (−90 a −85) | −84 % (−86 a −83) | −79 % (−80 a −78) | +48 % (+20 a +91) | 76 a 79 |
| freio, `localpayout` | +37 % (+30 a +42) | +66 % (+58 a +71) | +43 % (+37 a +46) | +32 % (+31 a +34) | 117 a 119 |
| freio com `foreign_contract` | −88 % (−91 a −85) | −78 % (−86 a −69) | −77 % (−78 a −76) | +37 % (+18 a +63) | 72 a 84 |
| freio com `payments_settle`, contra sem capital com `payments_settle` | −88 % (−90 a −84) | −80 % (−82 a −78) | −71 % (−72 a −70) | 0 % (−6 a +3) | 57 a 61 |

- **A causa é a remessa:** sem ela (`remit`), os três destinos crescem mais do que sem capital,
  e o ganho do Reino Unido some. Nas três amostras, o sinal é o mesmo.
- **Não é o desalojamento nem o calote.** Com `crowd` e com `default`, a perda fica na faixa do
  freio. Nos três destinos não há nenhum calote do governo até 2025, em nenhuma rodada.
- **Não é o tamanho do que sai.** Com a remessa limitada a 3 % do PIB por ano e o resto
  guardado no destino (`cap`), a perda é a mesma. Com o lucro reinvestido preso no destino
  (`norelease`), também.
- **Não é a falta de ajuste no balanço de pagamentos.** Com `payments_settle`, o comércio passa
  pelo fundo e pela reserva, e a perda é a mesma.
- **Não é o que o dono faz com o dinheiro.** Pôr a remessa na renda dos capitalistas do país do
  dono (`homepayout`) não muda o destino.
- **É a renda dos donos que some do destino.** Quando os 75 % do lucro que, numa fábrica
  nacional, viram renda dos capitalistas do país ficam no destino (`localpayout`), ele cresce. O
  dono estrangeiro leva os outros 25 %, e o PIB do mundo sobe de 84–95 para 117–119 trilhões.
- **O mecanismo** (conta minha, lido das séries da amostra 0):
  - na fábrica nacional, 75 % do lucro é salário dos capitalistas do estado
    (`wages[CAPITALIST]`), que gastam no país;
  - na estrangeira, a parte do dono sai inteira da divisão local. Mesmo quando o dinheiro fica no
    destino como lucro retido (`cap`), ele fica no fundo, que é poupança, não consumo;
  - a demanda do destino cai, as fábricas nacionais perdem e fecham, e o fundo encolhe: na
    Argentina, de 0,20 do PIB sem capital para 0,03 com o freio em 2025;
  - os preços caem (o nível de preços da Argentina em 2025 é 2,39 com o freio, contra 4,04 sem
    capital);
  - a mão de obra volta ao campo: o emprego no agro argentino vai de 1,0 para 5,1 milhões e o de
    serviços de 15,1 para 9,7 milhões;
  - os níveis nacionais da Argentina caem de 21.851 para 11.211 em 2025, enquanto os estrangeiros
    são 4.916.
- **A quebra holandesa de 1995** que a guerra estuda não aparece nestas rodadas. O PIB dos
  Países Baixos sobe sem parar de 1985 a 2025, sem capital, com o freio e com `localpayout`.
  Ela não vem do capital estrangeiro.

### Proposta de regra (conta minha; não medida contra dado de balanço de pagamentos)

**Proposta:** a parte do dono estrangeiro se divide no destino como a de um dono nacional. A
parte que em casa vira renda dos donos (`PAYOUT`, 75 %) é paga no destino: aos sócios e
acionistas locais, ao fisco e aos fornecedores. O dono estrangeiro leva a parte que em casa vai
ao fundo (25 %), em parte remetida e em parte reinvestida, como hoje (`REINVESTED`,
`RETAINED_RELEASE`). É o `localpayout` virando regra, atrás de uma chave nova, desligada.
- **Medido:** os destinos crescem em vez de cair, e o PIB do mundo fica mais perto do real.
- **Por que faz sentido:** o jogo não tem acionista local, imposto sobre o lucro nem gerência
  local. No jogo, toda a renda do dono sai; na vida real, só a renda líquida de investimento
  direto sai.
- **Contra:**
  - o dono estrangeiro passa a ganhar menos, e o retorno que o fundo espera ao escolher o sítio
    (`site_return`) também tem de cair na mesma proporção, ou o fundo vai escolher sítios por
    uma conta que não recebe;
  - o valor de 25 % é a parte do fundo no jogo, não uma medida da renda de investimento direto
    sobre o lucro.

**Alternativa:** calibrar a remessa pela renda de investimento direto paga ao exterior sobre o
PIB do destino, uma série do balanço de pagamentos do FMI. Pede a série com fonte em
`data/history/`, que ainda não existe.

**Antes de ligar o capital por padrão:**
1. A chave da regra, com `site_return` ajustado.
2. A rodada de 101 anos com 3 amostras.
3. O placar contra `fdi.csv` e o PIB por país.
4. A comparação da remessa com a série do FMI, quando ela entrar.

## 11. A chave `capital_local_payout` (RD1, 2026-12-04)

A proposta da seção 10 é a chave `capital_local_payout`, desligada, que depende de `foreign_flow`:
- **O lucro:** a parte do lucro de uma fábrica estrangeira que uma nacional paga aos donos
  (`PAYOUT`, 75 %) fica com os capitalistas do destino.
- **O dono estrangeiro:** leva o resto, `LOCAL_PAYOUT_OWNER_SHARE` = 1 − `PAYOUT`. Remete ou
  reinveste como hoje.
- **A escolha do sítio:** o fundo pesa cada sítio pela parte que leva.
  `foreign_capital::site_return_for` multiplica o retorno bruto por ela; os prêmios de risco e os
  custos ficam como estão. A taxa de casa com que o sítio é comparado também é multiplicada pela
  mesma parte (a opção 3, abaixo).

### Como se mede

- **Perfil:** cheio (65 chaves), 101 anos, 2 threads.
- **Amostras:** as três da seção 10. Cada rodada é comparada com a rodada sem capital da mesma
  amostra.
- **Rodadas novas** (da opção 2; as da opção 3 vêm abaixo):
  - `lpay`: `foreign_flow`, `capital_brake` e `capital_local_payout`;
  - `lpnobrake`: `foreign_flow` e `capital_local_payout`, sem o freio.
- **Saídas:**
  - `target/cap/d/lpay-<amostra>/` e `target/cap/d/lpnobrake-<amostra>/`, no worktree `bf-wt-fn4`;
  - a leitura em `target/cap/analyse_lp.py`, que grava `target/cap/table11.txt` e
    `target/cap/table11b.txt`.
- **Neutralidade:** sem a chave, o hash de 10 anos do perfil padrão é `71d55cda` e o do freio é
  `53e0dfcc`. Com a chave (e o freio), o hash é `2a8bfd06` na opção 3 (era `737a7663` na opção 2),
  igual entre números de threads e depois de recarregar o save.

### Resultado

PIB de 2025 contra a rodada sem capital da mesma amostra: a média e, entre parênteses, a menor
e a maior das três amostras.

| rodada | Argentina | Brasil | Raj | China | Reino Unido | PIB do mundo 2025 (tn) |
|---|---|---|---|---|---|---|
| freio | −88 % (−92 a −82) | −84 % (−86 a −81) | −76 % (−78 a −73) | −57 % (−66 a −45) | +78 % (+44 a +135) | 80 a 99 |
| freio, diagnóstico `localpayout` (sítio pesado pelo lucro inteiro) | +37 % (+30 a +42) | +66 % (+58 a +71) | +43 % (+37 a +46) | +39 % (+35 a +44) | +32 % (+31 a +34) | 117 a 120 |
| `lpay`: freio e a chave (sítio pesado por 25 %) | −1 % (−3 a 0) | +2 % (0 a +5) | −6 % (−17 a 0) | +1 % (−2 a +3) | +3 % (−1 a +7) | 97 a 98 |
| `lpnobrake`: a chave sem o freio | −6 % (−9 a −2) | −2 % (−5 a +1) | −4 % (−4 a −3) | 0 % (−5 a +4) | 0 % (−2 a +1) | 94 a 95 |

- **Sem capital:** o PIB do mundo em 2025 vai de 84 a 95 trilhões.
- **Os EUA** variam de +24 % a +382 % em todas as rodadas, a mesma faixa do ruído sem capital da
  seção 10, e ficam fora da leitura.

**Níveis estrangeiros sobre todos os níveis do mundo, amostra 0:**

| rodada | 1935 | 1955 | 1975 | 1995 | 2005 | 2015 | 2025 |
|---|---|---|---|---|---|---|---|
| freio | 3,2 % | 10,7 % | 14,6 % | 15,3 % | 16,1 % | 16,8 % | 18,0 % |
| diagnóstico `localpayout` | 3,1 % | 10,4 % | 14,5 % | 17,3 % | 18,2 % | 19,5 % | 20,9 % |
| `lpay` | 2,7 % | 8,5 % | 4,2 % | 2,2 % | 1,8 % | 1,4 % | 1,1 % |
| `lpnobrake` | 3,4 % | 9,2 % | 4,4 % | 2,2 % | 1,7 % | 1,3 % | 1,0 % |

**Entrada de investimento estrangeiro no mundo sobre o PIB do mundo, % ao ano, amostra 0**
(`tools/bench/fdi_compare.py`; a referência é a média ponderada pelo PIB do jogo, por isso muda
um pouco entre as rodadas):

| rodada | 1985 | 1995 | 2005 | 2015 |
|---|---|---|---|---|
| freio | 1,27 (ref. 0,5) | 1,37 (1,4) | 1,29 (4,7) | 1,08 (4,0) |
| diagnóstico `localpayout` | 0,75 (0,5) | 0,66 (1,5) | 1,04 (4,2) | 0,82 (3,9) |
| `lpay` | −0,01 (0,5) | −0,01 (1,4) | −0,01 (4,0) | 0,00 (3,9) |

**Leitura:**
- **A chave cura o destino, mas porque o capital some.** Com o sítio pesado por 25 % do retorno
  bruto, depois de 1955 quase nenhum sítio passa da taxa de casa (`hurdle`), que continua inteira (era a opção 2; a chave agora faz a 3, abaixo).
  Os níveis estrangeiros voltam a 1 % do mundo e o PIB fica igual ao da rodada sem capital.
- **Por que o fluxo morre** (conta minha): a taxa de casa é uma taxa de juro real, que o fundo
  compara com o retorno inteiro de uma fábrica em casa. Com a chave, ele compara essa mesma taxa
  com um quarto do retorno lá fora. Antes de 1955 a taxa de casa ainda é baixa e o fluxo começa;
  depois, não.
- **Pesando pelo lucro inteiro, o capital flui e o destino ganha.** É o diagnóstico `localpayout`:
  os níveis estrangeiros chegam a 21 % e a entrada fica perto da referência até 1995 e abaixo dela
  depois.
- **Calotes:** o México ainda tem calotes (de 11 a 56, conforme a rodada); a Argentina,
  o Brasil e o Raj não têm nenhum.
- **CPU de 101 anos:** de 538 a 555 s com a chave, contra 452 a 499 s com o freio e 428 a 462 s sem
  capital (`target/cap/d/<rodada>-<amostra>/cpu.txt`).

### A opção 3: a taxa de casa na mesma base

Medidas as três maneiras de pesar o sítio:
1. **Pelo retorno inteiro.** É o diagnóstico `localpayout`.
2. **Pela parte do dono, contra a taxa de casa inteira.** É o `lpay` acima.
3. **Pela parte do dono, contra a taxa de casa também multiplicada pela parte do dono.** Em casa,
   o fundo também só fica com 25 % do lucro; os 75 % vão aos donos. Agora é o que a chave faz:
   `home_return = hurdle × owner_share` em `econ::monthly::abroad`.

Os valores da tabela são medidos (`target/cap/analyse_lp3.py`, que grava `target/cap/table12.txt`).
- **Rodadas da opção 3:** `lpay3` (com o freio) e `lpnobrake3` (sem ele), com as mesmas três
  amostras.
- **Hash de 10 anos com a chave e o freio:** `2a8bfd06`. É o mesmo entre números de threads e depois
  de recarregar o save.

PIB de 2025 contra a rodada sem capital: a média e, entre parênteses, a menor e a maior das
amostras. Nas outras colunas vai a menor e a maior das três amostras.

| rodada | Argentina | Brasil | Raj | mundo (tn) | parte estrangeira 1955 | parte estrangeira 2025 | entrada 1985 | entrada 1995 | entrada 2005 | entrada 2015 | CPU 101 anos (s) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| sem capital | — | — | — | 84–95 | — | — | — | — | — | — | 428–462 |
| freio, sem a chave | −88 % (−92 a −82) | −84 % (−86 a −81) | −76 % (−78 a −73) | 80–99 | 10,5–11,8 % | 18,0–22,3 % | 0,70–1,27 | 0,88–1,37 | 1,27–1,30 | 0,67–1,08 | 452–499 |
| 1: freio, retorno inteiro | +37 % (+30 a +42) | +66 % (+58 a +71) | +43 % (+37 a +46) | 117–119 | 10,2–10,4 % | 20,3–20,9 % | 0,61–0,83 | 0,66–1,15 | 0,93–1,16 | 0,82–0,88 | 525–540 |
| 2: freio, `lpay` | −1 % (−3 a 0) | +2 % (0 a +5) | −6 % (−17 a 0) | 97–98 | 5,8–8,5 % | 0,6–1,1 % | −0,01 | −0,01 | −0,01 a 0,00 | 0,00 | 538–555 |
| 2: sem freio, `lpnobrake` | −6 % (−9 a −2) | −2 % (−5 a +1) | −4 % (−4 a −3) | 94–95 | 7,1–9,2 % | 0,7–1,0 % | −0,02 a −0,01 | −0,02 a 0,00 | −0,01 a 0,00 | −0,01 a 0,00 | 488–519 |
| **3: freio, `lpay3`** | **+39 % (+34 a +45)** | **+70 % (+62 a +79)** | **+54 % (+51 a +57)** | **120–121** | **9,8–10,3 %** | **19,4–20,3 %** | **0,63–0,78** | **0,76–1,01** | **1,00–1,05** | **0,77–0,88** | **574–590** |
| 3: sem freio, `lpnobrake3` | +51 % (+46 a +55) | +77 % (+72 a +80) | +279 % (+274 a +285) | 135–137 | 17,2–18,6 % | 50,6–51,4 % | 2,23–2,82 | 2,32–3,16 | 2,42–3,04 | 1,75–2,63 | 501–516 |

- **Entrada:** investimento estrangeiro que entra no mundo, sobre o PIB do mundo, em % ao ano
  (`tools/bench/fdi_compare.py`).
- **Referência da entrada, média ponderada pelo PIB do jogo:** 0,5 em 1985, 1,4 a 1,5 em 1995,
  3,9 a 4,7 em 2005 e 3,8 a 5,7 em 2015.
- **PIB do mundo real em 2025:** 133 trilhões (seção 9).

**Leitura:**
- **Medido: a opção 3 mantém o fluxo.** Com o freio, a parte estrangeira e a entrada ficam iguais
  às da opção 1 e às do freio sem a chave. Os destinos crescem em vez de cair, e o PIB do mundo vai
  a 120–121 trilhões.
- **Medido: a entrada fica na faixa de 0,5 a 4,7 %, mas abaixo da referência de 1995 em diante.**
  Com o freio, ela fica perto de 1 % e a referência vai a 4 %. O freio sem a chave tem a mesma
  falta.
- **Conta minha, sobre essa falta:** o teto do freio, 2 % do PIB de cada destino por ano
  (`MAX_INFLOW_BRAKED`), segura a entrada. Além disso, a referência inclui fusões e compras de
  empresas e dinheiro que só passa pelo país, que o jogo não tem.
- **Medido: sem o freio, a opção 3 passa do ponto.** Metade dos níveis do mundo fica estrangeira
  em 2025, e o Raj cresce 279 %. O freio continua necessário.
- **Medido: a CPU sobe.** Com a chave e o freio, 101 anos levam de 574 a 590 s, contra 452 a
  499 s com o freio sem a chave. Mais fábricas estrangeiras dão mais trabalho a cada semana.

**O que a chave faz no #555:** a opção 3. Ela continua desligada.

**Para ligar o capital por padrão:**
1. `foreign_flow`, `capital_brake` e `capital_local_payout` ligadas juntas.
2. O placar de 1925–2025 com as três.
3. A falta de entrada de 2005 em diante, na etapa de calibração.
4. A remessa contra a renda de investimento direto do FMI, também na calibração, quando a série
   entrar em `data/history/`.

## 12. As três chaves do capital juntas: o placar de 1925 a 2025 (RD1, 2026-12-04)

O perfil é o cheio (65 chaves) com `foreign_flow`, `capital_brake` e `capital_local_payout`
ligadas juntas. São as rodadas `lpay3` da seção 11, 101 anos, 2 threads, com as três amostras.
Elas vão contra o perfil cheio sem capital (`full`), nas mesmas amostras, e contra o freio sem a
chave nova (`brake`, só a amostra 0).
- **Placar:** `tools/history/scorecard.py --sim <rodada>/history.json --out <rodada>/score`.
- **Saídas:** em `target/cap/d/<rodada>-<amostra>/score/`, no worktree `bf-wt-fn4`. O resumo está
  em `target/cap/table13.txt`.
- **Valores:** tudo nesta seção é medido. Onde há três amostras, vai a menor e a maior.

### Placar

| perfil | PIB do mundo 1975 (tn) | 1995 | 2015 | 2025 (PIB 2022) | erro log. PIB pc 2025 | correlação de postos PIB pc 2025 | causa "convergência" | causa "sem ciclo nem guerra" |
|---|---|---|---|---|---|---|---|---|
| sem capital | 28,3–28,5 | 47,0–51,7 | 72,4–79,7 | 80,3–91,1 | 0,80–0,85 | 0,56–0,60 | 1,29–1,39 | 0,49–0,50 |
| freio sem a chave (amostra 0) | 30,6 | 56,8 | 87,1 | 95,4 | 1,09 | 0,53 | 1,68 | 0,48 |
| **as três chaves** | **31,3–32,0** | **59,0–59,9** | **101,3–101,5** | **114,4–115,8** | **0,76–0,80** | **0,50–0,52** | **1,02** | **0,48–0,49** |
| real | 26,8 | 50,0 | 109,3 | 133,4 | — | — | — | — |

**Outras linhas do placar em 2025**, sem capital / com as três chaves / real:
- população: 7,68–7,72 / 8,07–8,14 / 8,23 bilhões;
- emprego fora da agropecuária: 57–58 % / 53–54 % / 73 %;
- alfabetização: 81 % / 77 % / sem dado de 2025.

**Leitura:**
- **O PIB do mundo chega mais perto do real.** Em 2015, 101 trilhões contra 109 reais; sem
  capital, 72 a 80.
- **A distância entre países melhora no nível.** O erro do PIB por habitante cai de 0,80–0,85 para
  0,76–0,80, e a causa "convergência" cai de 1,29–1,39 para 1,02. É a primeira vez que o capital
  melhora o placar por país. Na seção 9, o freio sozinho piorava os dois.
- **A ordem dos países piora um pouco.** A correlação de postos cai de 0,56–0,60 para 0,50–0,52.
- **O emprego fora do campo e a alfabetização caem.** Mais gente fica no campo nos destinos do
  capital.
- **A Depressão continua sem acontecer.** Nenhum país grande entra em pânico de 1928 a 1931 em
  nenhuma rodada. A causa "sem ciclo nem guerra" não muda.

### Crises, calotes e hash

| perfil | pânicos até 2025 | corridas | calotes até 2025 (mundo) | hash de 101 anos |
|---|---|---|---|---|
| sem capital | 98–112 | 93–95 | 293 (amostra 0) | `b69a83dc` (amostra 0) |
| freio sem a chave (amostra 0) | 106 | 92 | 224 | `e8ca35f2` |
| as três chaves | 103–109 | 90–93 | 206–217 | `9920f066`, `4085c1b8`, `c09f2ebd` |

- **Contagem:** os pânicos e as corridas saem das linhas `confidence` de `run.txt`, e os calotes de
  `defaults` em `history.json`.
- **Determinismo:** salvar em 1975 e recarregar dá o mesmo hash nas três amostras.
- **CPU de 101 anos:** de 574 a 590 s, contra 428 a 462 s sem capital (+31 % no pior caso). Ver a
  seção 11.

### Para ligar o capital por padrão

As três chaves juntas são as primeiras rodadas do estudo em que o capital estrangeiro melhora o
PIB do mundo e o erro por país ao mesmo tempo. Ligar no padrão é decisão do dono. O que pesa,
medido:
- **A favor:**
  - o PIB do mundo sobe de 80–91 para 114–116 trilhões, mais perto dos 133 reais;
  - o erro do PIB por habitante cai;
  - a causa "convergência" cai de 1,3 para 1,0.
- **Contra:**
  - a ordem dos países piora (0,58 para 0,51);
  - o emprego fora do campo cai 4 pontos;
  - a CPU de 101 anos sobe até 31 %;
  - a entrada de capital fica perto de 1 % do PIB depois de 2005, contra 4 % na referência (seção
    11).

Ligar no padrão muda o hash de referência e o placar de todos os threads. Pela decisão do dono
de 2026-11-17 (funcionalidade antes de equilíbrio), isso só entra depois das rodadas de
performance.

## 13. Por que o dono perde com as três chaves sobre o perfil `rd1` (estudo, 2026-12-05)

Pedido do orquestrador: sobre o perfil `rd1` (`rules-together.pt-BR.md`), as três chaves da seção
12 pioram o placar. A correlação de postos do PIB por habitante cai de 0,64 para 0,50, e a metrópole
britânica vai de 1,43 para 0,73 vez a referência (`calibration-econ.pt-BR.md`, item 10). A pergunta
era para onde vai o capital e por quê. Só estudo: nenhuma regra mudou.

### As rodadas

- `rd1` e `rd1` + `foreign_flow`, `capital_brake` e `capital_local_payout` (a rodada `cp1`),
  101 anos, 2 threads, uma amostra de cada, binário do ramo `rd1/profile-on` sobre o `main`
  `cae6cabd`. Hashes `903c354e` e `f5c2b82f`.
- Uma sonda de 20 anos da `cp1` com o Reino Unido, a Romênia e a China de 1930 a 1944
  (`--probe GBR,ROM,CHN@1930-1944`).
- As saídas ficam fora do repositório, em `~/Projects/bf-study-data/econ-cal/`.

### Medido: para onde vai

Em 2025, 21,5 % dos níveis do mundo têm dono estrangeiro (linha `foreign` da saída).
- **Os donos:** Reino Unido 108.029 níveis fora, Alemanha 75.265, França 70.554, China 65.689,
  Romênia 45.285, EUA 32.899.
- **Os destinos:** Raj 97.045 (31 % dos seus níveis), Países Baixos 39.204 (32 %), China 38.920
  (20 %), França 19.118 (28 %), Brasil 13.308 (12 %), Itália 12.470 (28 %).

**O capital não some, muda de lugar.** Níveis do país em 2025 (`levels` e `levels_foreign` de
`history.json`; os de fora, da linha `foreign`):

| País | `rd1` | `cp1`: próprios em casa | `cp1`: fora | Soma contra `rd1` | PIB de 2025 contra `rd1` |
|---|---|---|---|---|---|
| Reino Unido | 159.387 | 49.675 | 108.029 | −1 % | −59 % |
| França | 134.547 | 49.271 | 70.554 | −11 % | −42 % |
| Alemanha | 26.650 | 27.149 | 75.265 | +284 % | −5 % |
| China | 210.042 | 157.139 | 65.689 | +6 % | +32 % |
| Romênia | 29.848 | 26.316 | 45.285 | +140 % | −16 % |
| EUA | 107.115 | 107.316 | 32.899 | +31 % | +23 % |

Os destinos ganham: Raj +69 %, Brasil +40 %, Argentina +34 %, China +32 %. Os Países Baixos perdem
77 %, com a população da metrópole 40 % menor em 2025.

### Medido e lido no código: por quê

**1. A saída lê a sobra do mês.** O fundo manda para fora, a cada mês, até 20 % do que sobrou
depois das obras de casa (`econ/monthly.rs`, `allocate_capped` sobre `leftover`, com
`ABROAD_CAP_BRAKED`). Não importa se o país tem pouco ou muito capital. A sonda, fundo menos o
comprometido na linha `probe-invest` de janeiro (conta minha sobre o medido):

| | 1932 | 1938 | 1944 |
|---|---|---|---|
| Reino Unido | 20 % | 14 % | 83 % |
| Romênia | 21 % | 20 % | 21 % |
| China | 62 % | 78 % | 83 % |

A taxa de casa (`hurdle`) é 0,130 nos três, menos a Romênia em 1932 (0,139) e 1938 (0,171). Um país
pobre com a fila de obras curta tem sobra e exporta. Por isso a China, a Romênia, a Hungria e o
México estão entre os donos.

**2. O dono leva 25 %; o país do dono perde os 75 %.** Com `capital_local_payout`, 75 % do lucro de
uma fábrica estrangeira fica com os capitalistas do destino (seção 11). Para o fundo a conta é
simétrica: em casa ele também só guarda 25 %, e o resto é a renda dos donos. Por isso a escolha
compara o retorno de fora × 25 % com a taxa de casa × 25 % (a opção 3). Para o país do dono não é:
a obra em casa deixa 100 % do lucro no país, 75 % com os capitalistas de casa e 25 % no fundo; a de
fora devolve 25 %. É o espelho da seção 10. Antes da chave, o destino perdia a renda dos donos; com
ela, quem perde é o país do dono.

**3. Por que o Reino Unido e a França perdem e a Alemanha não.** No `rd1` a sobra britânica e a
francesa viram obra em casa mais tarde: os níveis do Reino Unido vão de 123.807 em 1995 para
159.387 em 2025. Na `cp1` essa sobra já saiu. A sobra alemã ficava parada no `rd1` (26.650 níveis em
2025), então mandá-la para fora não tira nada de casa.

**4. O placar.** Os ricos que exportam caem e os pobres que recebem sobem, e a ordem dos países
embaralha: posto de 0,64 para 0,50, erro do PIB por habitante de 0,66 para 0,72.

### Lido no código: uma conta com duas bases

O filtro do sítio (`c.net > home_return`, em `econ/monthly.rs`) usa o retorno já multiplicado pela
parte do dono. `allocate_capped` (`foreign_capital.rs`) recalcula o retorno com `site_return`, sem a
parte do dono, e pesa cada sítio pelo excesso desse retorno inteiro sobre a taxa de casa × 25 %. O
total que sai não muda, porque é a sobra × 20 %; muda só a divisão entre os destinos. Não medido.

### O que medir antes de propor (pedido do orquestrador)

Em ramo descartável, sobre `rd1` + as três chaves, com a mesma tabela (níveis próprios em casa e
fora; PIB do Reino Unido, da França, da Alemanha, do Raj e da China; posto; erro do PIB por
habitante):
- **(b)** comparar o retorno de fora com o que a obra em casa rende ao país do dono;
- **(a)** a saída lendo a diferença entre o retorno de casa e o de fora, em vez da sobra do mês.

## 14. As chaves `capital_by_gap` e `host_share_risk` (CP2, 2026-12-05)

Estudo em ramo descartável sobre o `main` `cae6cabd`, perfil `rd1` (81 chaves) + as três chaves da
seção 12, 101 anos, 2 threads, uma amostra de cada. As saídas ficam fora do repositório. Mede as
correções da seção 13 e o que faltava nelas.

### As opções que não fecham

| 2025 | `rd1` | `cp1` | (a) limiar | (a2) | (b) | (b50) |
|---|---|---|---|---|---|---|
| Fatia estrangeira dos níveis | 0 % | 21,5 % | 21,2 % | 21,5 % | 0 % | 0 % |
| PIB do Reino Unido contra `rd1` | – | −59 % | −50 % | −55 % | 0 % | +3 % |
| PIB da França | – | −42 % | −22 % | −68 % | −2 % | −4 % |
| Posto do PIB por habitante | 0,64 | 0,50 | 0,50 | 0,53 | 0,61 | 0,65 |
| Erro do PIB por habitante | 0,66 | 0,72 | 0,71 | 0,71 | 0,66 | 0,64 |

- **(a) limiar:** a taxa de casa é a melhor obra de casa do mesmo tipo. Quase nada muda.
- **(a2):** o que sai é o dinheiro livre do fundo × 20 % × `g / (g + h)` (g: o excesso do melhor sítio
  de fora sobre a taxa de casa h). Com h perto de 0,03, a fração fica perto do teto.
- **(b):** a taxa de casa conta 100 %, contra 25 % do retorno de fora. O fluxo morre: fora só ganha
  acima de 4 × a taxa de casa (conta minha). (b50), com a média das duas bases, exige 2,5 ×.
- **Teto da a2 em 10, 5 e 2 %:** a fatia de 2025 fica em 19,9, 20,3 e 16,6 % e o posto em 0,57,
  0,55 e 0,54. O teto freia o fluxo, mas o estoque só cresce.
- **Repatriação de 3 e 8 % ao ano** (cada participação passa ao dono local por sorteio): a fatia
  cai para 8,8 e 4,2 %, mas o posto fica em 0,53 e 0,55. O que derruba a metrópole é a saída, não o
  estoque.
- **Limite por hospedeiro de 15 % e 30 %:** posto 0,62 e 0,59. Entra na faixa, mas é freio
  mecânico, sem lei real conhecida.

### O desenho: o volume pela diferença e o risco pela fatia

Sobre a a2 com teto de 5 %, o risco de um sítio sobe com a fatia estrangeira já instalada no
hospedeiro: k × (níveis estrangeiros ÷ níveis do país), no mesmo termo do prêmio de expropriação
(concorrência com as fábricas de fora e risco político).

| 2025 | `rd1` | k 0,04 | k 0,08 | k 0,15 | k 0,25 | k 0,40 | k 0,70 |
|---|---|---|---|---|---|---|---|
| Fatia em 1955 / 1995 / 2025 | 0 | 11,5 / 13,5 / 14,6 | 10,3 / 10,9 / 11,3 | 8,1 / 7,9 / 7,2 | 5,6 / 5,3 / 4,9 | 3,7 / 3,7 / 3,5 | 2,3 / 2,6 / 2,6 |
| PIB do Reino Unido | – | −3 % | −6 % | −15 % | −13 % | −18 % | −16 % |
| PIB da França | – | −47 % | −45 % | −31 % | −39 % | −42 % | −37 % |
| Posto | 0,64 | 0,57 | 0,59 | 0,63 | 0,63 | 0,64 | 0,60 |
| Erro do PIB por habitante | 0,66 | 0,69 | 0,66 | 0,61 | 0,62 | 0,63 | 0,65 |

As duas partes são necessárias. Com k 0,15 sobre a `cp1` sem a a2, a fatia fica em 9 %, mas o
posto cai para 0,54 e o Reino Unido e a França perdem 55 %. Com a a2 no teto de 20 %, o posto fica
em 0,61.

**Dependência, não meta.** Lipsey (NBER WP 8665) estima a produção internacionalizada em ≈2 % da
produção mundial no fim dos anos 1950, ≈5 % no fim dos 1970 e ≈8 % no fim dos 1990. Com k 0,15 a
fatia sobe rápido até ≈8 % e para lá; a subida lenta da referência não aparece. Obstfeld e Taylor
(NBER WP 8846, tabela 2) medem outra coisa: os ativos externos brutos, com carteira e crédito, sobre
o PIB mundial (0,18 em 1914, 0,11 em 1938, 0,06 em 1960, 0,62 em 1995).

**O que fica aberto: a França.** Com k 0,15, a metrópole francesa tem a mesma população e o mesmo
emprego por setor que no `rd1`, mas o PIB por habitante é 36 % menor em 2025. A produção física da
metrópole cai (aço −53 %, automóveis −58 %, cimento −63 %) e o emprego informal quase dobra. Fora
estão 12 mil níveis franceses (dois terços no Raj), e a remessa de lucros recebida fica em 0,8–0,9 %
do PIB por ano. Trazer de volta os níveis de fora daria +13 % de níveis (conta minha). A leitura,
ainda não medida, é que a França perde por competição com a indústria erguida no Raj e na China.

### No código

- `capital_by_gap` (`econ/monthly.rs`, `foreign_capital::by_gap_share`): o fundo manda para fora o
  dinheiro livre (antes das obras de casa) × `GAP_CAP` (5 %) × `g / (g + h)`, no máximo o caixa que
  as obras de casa não gastaram no mês, com obras esperando ou não. Substitui a regra da sobra.
- `host_share_risk` (`foreign_capital::host_share_premium`): o prêmio de risco do sítio soma
  `HOST_SHARE_PREMIUM` (0,15) × a fatia estrangeira dos níveis do hospedeiro.
- As duas precisam de `foreign_flow`; desligadas, a hash não muda. `GAP_CAP` e `HOST_SHARE_PREMIUM`
  são valores de calibração.

### Medido no PR

No `main` `590df1e0`, 2 threads, Nice 19. Os nomes do perfil `rd1` (81 chaves) vão por `BF_RULES`.

| | Hash |
|---|---|
| Padrão, 10 anos | `71d55cda` (igual ao `main`) |
| `rd1` + as três da seção 12 + as duas, 10 anos (determinismo entre threads e salvar/carregar OK) | `eae048e8` |
| `rd1`, 101 anos | `903c354e` (igual ao de `cae6cabd`) |
| `rd1` + as três, 101 anos | `f5c2b82f` (igual) |
| `rd1` + as três + as duas, 101 anos | `04d7b241` |

| 2025 | `rd1` | + as três | + as três + as duas |
|---|---|---|---|
| Fatia em 1955 / 1975 / 1995 / 2025 | 0 | 12,1 / 16,1 / 19,1 / 21,5 % | 7,9 / 7,8 / 8,0 / 7,3 % |
| Reino Unido: próprios em casa / fora | 159.387 / – | 49.675 / 108.029 | 144.924 / 45.039 |
| PIB do Reino Unido | – | −59 % | −14 % |
| PIB da França | – | −42 % | −41 % |
| PIB da Alemanha | – | −5 % | +2 % |
| PIB do Raj | – | +69 % | +36 % |
| PIB da China | – | +32 % | +59 % |
| Mundo | 107,9 tri | +4 % | +5 % |
| Posto do PIB por habitante | 0,64 | 0,50 | 0,62 |
| Erro do PIB por habitante | 0,66 | 0,72 | 0,64 |

A hash de 101 anos difere da do estudo (`4f164a78`) porque a conta do prêmio arredonda de outro
jeito. O resultado é o mesmo dentro do ruído de uma amostra (posto 0,63 no estudo, 0,62 aqui); a
França varia mais (−31 % no estudo, −41 % aqui).
