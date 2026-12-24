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
folder-seal-money = Pasta da Moeda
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
