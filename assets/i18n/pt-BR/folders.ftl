# As pastas do governo: quem decide cada alavanca (chave folder_delegation)

folder-money = Pasta da Moeda
folder-all-delegated = A pasta decide todas as alavancas do governo nesta aba.
folder-all-yours = Todas as alavancas do governo nesta aba são suas.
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
