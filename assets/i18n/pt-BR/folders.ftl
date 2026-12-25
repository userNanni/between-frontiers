# As pastas do governo: quem decide cada alavanca (chave folder_delegation)

folder-money = Pasta da Moeda
folder-all-delegated = A pasta decide todas as alavancas dela.
folder-all-yours = Todas as alavancas da pasta são suas.
folder-yours-count = { $n ->
    [1] 1 das { $total } alavancas é sua
   *[other] { $n } das { $total } alavancas são suas
}; a pasta decide as outras.
folder-directive = Diretriz: manter o rumo. A alavanca que você assume começa do valor de hoje, e a pasta segue com o resto.
folder-directive-all-yours = A pasta não decide nenhuma destas alavancas até você devolver uma.
folder-count-bank = A taxa básica não entra na conta: o banco central é autônomo e a decide.
folder-take-all = Assumir a pasta
folder-give-back-all = Devolver a pasta
folder-take = Assumir
folder-give-back = Devolver à pasta
folder-seal-yours = Sua
folder-seal-bank = Banco central

folder-bank = Banco central
folder-bank-tip = Quem manda no banco central decide os juros e se ele compra título novo do Tesouro.
folder-bank-why-subordinate = O banco responde ao Tesouro até 1990, ou até um plano de estabilização depois de um ano de inflação acima de 200 %.
folder-bank-why-since = O banco é autônomo desde { $year }.
folder-bank-why-autonomous = O banco é autônomo: decide os juros e não compra título novo do Tesouro.
folder-bank-means-subordinate = O governo pode decidir os juros, e o banco compra os títulos que ninguém mais compra. Emitir para pagar a conta do Tesouro vira inflação.
folder-bank-means-autonomous = O banco decide os juros para trazer a inflação à meta e não compra título novo do Tesouro. O governo perde os juros até o banco voltar a responder ao Tesouro.

folder-rate-why = A inflação está em { $inflation } e a meta é { $target }: a pasta sobe os juros quando ela passa da meta e quando as fábricas trabalham acima do costume.
folder-rate-why-bank = O banco central é autônomo e decide os juros. Para o governo decidir, o banco precisa responder ao Tesouro.
folder-rate-why-gold = A defesa do ouro soma { $points }.
folder-rate-kept = A sua taxa de { $rate } fica guardada e volta a valer se isso acontecer.
folder-rate-means = Juros abaixo do que a inflação pede criam moeda e empurram os preços; acima, seguram os preços e o emprego.
folder-rate-set = Juros do governo
folder-rate-step = Meio ponto por clique.

folder-issue-order = Primeiro em casa
folder-issue-home = { $share } em casa
folder-issue-tip = Em que praça o Tesouro vende os títulos novos.
folder-issue-why = O Tesouro recorre primeiro à poupança nacional, depois ao banco central, se ele responder ao Tesouro, e por fim ao exterior. Os credores estrangeiros definem a parcela em dólares. Ao assumir, a divisão começa pela que a dívida tem hoje.

folder-posture-leave = Sair do ouro
folder-posture-tip = O que o país faz quando a cobertura das reservas passa semanas abaixo do piso. Ao assumir, o governo começa por defender a paridade.

folder-controls-why = A pasta só fecha a fronteira ao capital quando segura a paridade sob controle cambial.
folder-controls-means = O governo decide quando o capital pode entrar e sair.

gold-by-folder = muda nas Agendas
gold-below-floor-folder = Abaixo do piso há { $weeks } { $weeks ->
    [one] semana
   *[other] semanas
}: a pasta tira o país do padrão-ouro em { $left } { $left ->
    [one] semana
   *[other] semanas
}.
gold-choice-folder-title = Devolver o câmbio à pasta da Moeda
gold-choice-folder-means = A pasta volta a decidir: sai do ouro abaixo do piso e volta a ele com inflação baixa e cobertura bastante.
gold-choice-folder-confirm = Devolver o câmbio à pasta da Moeda vale na semana que vem. Um ponto de restauração é gravado antes.

folder-trade = Pasta do Comércio
folder-goods = Tarifa por bem
folder-goods-tip = A tarifa que cada bem importado paga. Os pontos por parceiro somam-se a ela, e os acordos em vigor limitam o resultado.
folder-goods-why = A pasta cobra de todos os bens a mesma tarifa, a da lei de comércio em vigor.
folder-goods-means = Os bens que o governo não fixou seguem com a tarifa da lei de comércio.
folder-goods-rule = Da pasta
folder-goods-basis = Cada bem paga a tarifa da lei de comércio em vigor, que a pasta segue, ou a que o governo fixou. Os pontos de um parceiro somam-se à tarifa de cada bem, e os acordos em vigor limitam o resultado.
folder-partners = Pontos por parceiro
folder-partners-count = { $n ->
    [0] nenhum país
    [1] 1 país
   *[other] { $n } países
}
folder-partners-why = A cada trimestre, a pasta sobe um degrau a tarifa de um país hostil de quem a economia depende pouco, e desce quando a hostilidade cai. Mudar os pontos de um país assume a alavanca.
folder-partners-still = A pasta mantém os pontos como estão. Mudar os pontos de um país assume a alavanca.
folder-partners-means = A pasta não muda mais estes pontos. Devolvida, ela parte dos pontos de hoje, um degrau por trimestre.
folder-moves = O que a pasta mudou
folder-move-points = { $when }, { $country }: de { $from } para { $to }. { $why }

folder-motive-hostility = A hostilidade com { ART($country) } chegou a { $value } de 1.000.
folder-motive-calmer = A hostilidade com { ART($country) } caiu para { $value } de 1.000.
folder-motive-dependence = { ART($country, caps: 1) } { V($country, "vende", "vendem") } { $value } do que o país importa: pressionar sairia caro.
folder-motive-no-substitute = { ART($country, caps: 1) } { V($country, "é", "são") } o único grande vendedor de um tipo de bem que o país compra.
folder-motive-war = O país está em guerra com { ART($country) }.
folder-motive-crisis = Há uma crise aberta com { ART($country) }.
folder-motive-peace = Não há mais guerra nem crise com { ART($country) }.
folder-motive-cover = As reservas estão abaixo da cobertura legal há { $weeks } { $weeks ->
    [one] semana
   *[other] semanas
}, e o desemprego subiu { $points } em um ano.

folder-offers = Propostas das pastas
folder-offers-hint = Atos raros que uma pasta do governo só faz com a sua assinatura.
folder-offer-embargo = Embargo { A($country) }
folder-offer-lift = Levantar o embargo { A($country) }
folder-offer-devalue = Desvalorizar a moeda e ficar no ouro
folder-offer-devalue-means = A paridade passa de { $from } para { $to } (1925 = 100), { $share } de uma vez, na semana que vem: a cobertura das reservas melhora e as exportações ficam mais baratas lá fora. O país continua no padrão-ouro.
folder-offer-by = Proposta da { $folder }, desde { $when }.
folder-offer-why = Por quê
folder-offer-changes = O que muda
folder-offer-refuse-means = Recusada, a pasta só volta a propor depois que o motivo passar e aparecer de novo.
folder-offer-sign = Assinar
folder-offer-refuse = Recusar
outliner-folder-offer = Uma pasta do governo pede a sua assinatura. Clique para ver.

folder-defence = Pasta da Defesa
folder-military-tip = Quanto do orçamento de bens do Estado compra bens militares. O resto compra bens civis. O teto militar paga a manutenção das forças, as encomendas e o depósito.
folder-military-room = Teto militar nesta semana: { $room }.
folder-military-why = A cada trimestre, a pasta dá um passo na direção do que a ameaça dos países hostis pede. Em guerra, dá um passo por mês, conforme o apoio à guerra.
folder-military-still = A pasta segue o peso dos bens militares na cesta de compras do Estado.
folder-military-means = A pasta não muda mais esta parte. Devolvida, ela parte do valor de hoje, um passo por vez.
folder-military-means-basket = A pasta não muda mais esta parte. Devolvida, ela volta ao peso dos bens militares na cesta de compras do Estado.
folder-military-elsewhere = Parte militar das compras: { $share }, na Pasta da Defesa
folder-military-open = Abrir Forças
folder-orders = Encomendas de janeiro
folder-orders-tip = Navios e aviões encomendados no começo de cada ano com uma parte do que sobra do orçamento militar. As encomendas que você faz à mão entram na mesma fila.
folder-orders-january = da pasta
folder-orders-yours = só as suas
folder-orders-why = Em janeiro, a pasta encomenda navios e aviões com uma parte do que sobra do orçamento militar no ano, se o país não estiver mobilizado.
folder-orders-means = A pasta não encomenda mais nada em janeiro. O que já está na fila continua.
folder-move-military = { $when }, parte militar das compras: de { $from } para { $to }. { $why }
folder-move-orders = { $when }, { $unit }: { $amount }. { $why }

folder-motive-threat = As potências hostis que alcançam o país somam { $value } da força dele.
folder-motive-support = O país está em guerra, e o apoio a ela é de { $value }.
folder-motive-no-forces = O país não tem forças nem encomendas.
folder-motive-spare = A encomenda usa { $value } do que sobra do orçamento militar no ano.
folder-motive-rival-bomb = Um país hostil testou uma arma nuclear.
folder-motive-powers-war = O país está em guerra com outra grande potência.
folder-motive-drive = O esforço militar do país está em { $value } do máximo de um tempo de paz.
folder-motive-war-time = O país está em guerra.
folder-motive-service-law = O serviço vai ao prazo da lei de serviço militar em vigor.

folder-offer-programme = Começar um programa nuclear
folder-offer-programme-means = O programa começa com { $share } do PIB por ano, por fora do teto militar. Na aba Forças você muda essa parcela ou encerra o programa.

folder-service = Meses de serviço
folder-service-tip = Quanto tempo o recruta serve. Um serviço mais longo aumenta o exército de paz e tira mais homens do trabalho.
folder-service-why = Em janeiro, a pasta ajusta o prazo ao esforço militar do país, alguns meses por ano. Sem ameaça, volta ao prazo da lei.
folder-service-means = A pasta não muda mais o prazo. Você o altera nas Agendas, no item "Forças armadas em paz".
folder-move-service = { $when }, meses de serviço: de { $from } para { $to }. { $why }

folder-offer-law = Mudar a lei de serviço militar: { $law }
folder-offer-law-means = { $what } A lei muda no dia seguinte. A aba Leis mostra os grupos a favor e contra.

folder-research = Pasta da Pesquisa
folder-works = Pasta das Obras
folder-motive-nothing-in-time = Nenhuma técnica militar aberta já é do seu tempo.

folder-order = Ordem das obras
folder-order-tip = Quem recebe primeiro os pontos de construção quando falta material ou dinheiro.
folder-order-rule = ordem de chegada
folder-order-yours = a sua
folder-order-why = A pasta segue a ordem de chegada. Subir ou descer uma obra assume a ordem.
folder-order-means = A pasta não muda mais a ordem. Devolvida, a fila volta à ordem de chegada.
folder-weights = Pesos das obras novas
folder-weights-tip = Como o dinheiro de obra nova se divide entre os tipos de obra pública.
folder-weights-rule = os da pasta
folder-weights-yours = os seus
folder-weights-why = A pasta divide o dinheiro pelos mesmos pesos dos outros países. Mudar um peso assume todos.
folder-weights-means = A pasta segue os seus pesos ao propor obra nova. Devolvidos, eles voltam aos da pasta.

folder-focus = Foco da pesquisa
folder-focus-why = Em janeiro, a pasta escolhe uma técnica militar se o esforço militar do país pedir. Sem isso, a pesquisa segue para a ciência mais barata.
folder-focus-still = Sem foco, a pesquisa segue para a ciência mais barata. Escolher uma técnica assume o foco.
folder-focus-moved = A pasta mudou o foco em { $when }. { $why }
folder-focus-means = A pasta não muda mais o foco.
folder-focus-done = Foco concluído: até janeiro, a pesquisa segue para a ciência mais barata.
folder-focus-done-yours = Foco concluído: a pesquisa segue para a ciência mais barata. Escolha outra técnica ou devolva o foco à pasta.

folder-overview = Pastas do governo
folder-overview-here = Nesta aba
folder-overview-delegated = a pasta decide tudo
folder-overview-yours = tudo com você
folder-overview-some = { $n } de { $total } alavancas com você
folder-overview-open = Abrir

folder-treasury = Pasta da Fazenda
folder-treasury-tax = O imposto de renda não entra na conta: sem alíquotas suas, ele ainda segue o calendário.
folder-treasury-war-economy = A economia de guerra também não entra na conta.
folder-treasury-basis = O decreto vale no mês seguinte e o efeito anda no ritmo real: contratar e demitir leva meses.

folder-payroll-tip = Servidores e clero pagos pelo Tesouro, por mil habitantes.
folder-payroll-why = Servidores: { $servants }. Clero: { $clergy }. A cada mês a pasta contrata um décimo do que falta, e não demite.
folder-pay-tip = O salário dos servidores em relação ao salário privado da mesma profissão.
folder-pay-why = A pasta segue o costume da época: cada profissão recebe esta parte do salário privado.
folder-reserve-tip = Semanas de receita que o Tesouro guarda em caixa antes de começar obra.
folder-reserve-value = { $weeks } { $weeks ->
    [one] semana
   *[other] semanas
}
folder-reserve-why = Acima do dobro desta reserva, a pasta gasta um décimo do excesso por semana, e paga dívida se ela passar de 60 % do PIB.

folder-cap-tip = O maior déficit que as compras do Estado podem abrir no ano, em parte do PIB. A dívida e os juros continuam a freá-lo.
folder-cap-why = Em paz, { $rule } do PIB por ano. Qualquer guerra, até uma revolta colonial, abre o teto para { $war }, e o que passar vira dívida. O dinheiro novo também paga compras civis.
folder-cap-why-levels = Em paz, { $rule } do PIB por ano. Uma guerra abre o teto para { $war } só do nível 1 de mobilização em diante; no nível 0, ele continua o da paz. O que passar vira dívida. O dinheiro novo também paga compras civis.
folder-cap-still = A pasta mantém este alvo em paz e em guerra. A dívida e os juros continuam a freá-lo.
folder-cap-means = A pasta não muda mais este teto, nem em guerra. Devolvido, ele volta a { $rule } do PIB por ano.

folder-purchases-tip = Os bens e serviços que o Estado compra, em relação ao orçamento que a receita e o teto de déficit dão.
folder-purchases-why = A pasta gasta o orçamento inteiro: { $budget } por semana. Em guerra, passa dele quando a maior parte militar não basta.
folder-purchases-still = A pasta gasta o orçamento inteiro: { $budget } por semana.

folder-propaganda-tip = O que o governo paga por propaganda, em parte do PIB por ano, além da mídia que já é do Estado.
folder-propaganda-why = A pasta não paga propaganda: conta só com a mídia do Estado que as leis dão.

folder-move-cap-up = { $when }, teto de déficit: de { $from } para { $to } do PIB por ano, pago com dívida. { $why }
folder-move-cap-down = { $when }, teto de déficit: de { $from } para { $to } do PIB por ano. { $why }
folder-move-purchases = { $when }, compras do Estado: de { $from } para { $to } do orçamento. { $why }
folder-motive-war-over = O país não está mais em guerra.
