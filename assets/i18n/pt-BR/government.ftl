## Janela do governo: orçamento, moeda e dívida. Valores em dólares a preços-base de 1925.

gov-pct = { $value } %
gov-pct-under = menos de { $value } %
gov-pct-gdp-year = { $value } % do PIB/ano
gov-no-economy = Este país não tem economia simulada.
gov-pending = Pausado: as mudanças valem quando o tempo voltar a correr.
gov-budget-basis = Estimativa anual em dólares a preços-base de 1925 (última semana × 52). Passe o cursor sobre um valor para ver o cálculo.
gov-gdp-with-colonies = O PIB das porcentagens é o do ano passado, com as colônias: { $gdp }.
gov-money-basis = Taxas e inflação em % ao ano; índices com 1925 = 100. Passe o cursor sobre um valor para ver o cálculo.

## Orçamento
gov-revenue = Receita por ano
gov-income-tax = Imposto de renda
gov-tip-income-tax = O imposto de renda das três classes, as linhas abaixo.
gov-indirect-tax = Imposto sobre consumo
gov-cap-class = { $class } { $cap }
gov-tip-indirect =
    A lei de tributação em vigor põe teto no imposto de renda: { $caps }.
    O que os tetos impedem a regra de cobrar (a média do corte das três classes) é cobrado no consumo, até { $ceiling }.
    Alíquota sobre consumo: { $rate }. Última semana: { $week }.
gov-state-firms = Estado na indústria
gov-tip-state-firms =
    O Estado é dono de { $ownership } da indústria; { $paid } do que essa parte rende vai ao Tesouro, pela lei de propriedade em vigor. O lucro das empresas do próprio Estado entra inteiro.
    Última semana: { $week }.
gov-customs = Receita aduaneira
gov-tip-customs =
    A tarifa sobre cada bem comprado de fora, parceiro a parceiro: a tarifa do bem (a regra histórica ou a fixada pelo governo, mais os pontos do parceiro, dentro dos acordos em vigor) vezes o que se importou, a preços de base, somada.
    Última semana: { $week } × 52 = { $year } ({ $gdp } do PIB).
gov-revenue-total = Receita total
gov-class-0 = Classe baixa
gov-class-1 = Classe média
gov-class-2 = Classe alta
gov-class-0-members = camponeses, trabalhadores rurais, operários, clero e soldados
gov-class-1-members = qualificados, escriturários, engenheiros, profissionais liberais e servidores
gov-class-2-members = gerentes, capitalistas e proprietários de terra
gov-tip-class-tax =
    { $people } pessoas: { $members }.
    Renda depois do imposto: { $income } por ano.
    Alíquota: { $rate }. Imposto = renda × alíquota ÷ (1 − alíquota) = { $tax }.
gov-tip-revenue =
    Receita da última semana, todas as fontes: { $week } × 52 = { $year } ({ $gdp } do PIB).
    Média do trimestre: { $avg } por ano.
gov-spending = Despesa por ano
gov-spending-total = Despesa total
gov-spend-0 = Funcionalismo
gov-spend-1 = Compras
gov-spend-2 = Escolas, saúde e pesquisa
gov-spend-3 = Obra pública
gov-spend-4 = Juros
gov-spend-research = …dos quais pesquisa
gov-tip-payroll =
    { $workers } servidores, clérigos e soldados, pagos a { $pay } do salário médio do país vezes o peso da profissão.
    É obrigação: paga mesmo com o caixa no vermelho.
gov-tip-goods =
    O que o Estado compra, a preço-base: serviços 30 %; transporte 10 %; papel 10 %; remédios 10 %; armas leves 10 %; munição 10 %; navios de guerra 10 %; artilharia 5 %; aviões militares 5 %.
    Regra da semana, por ano: receita média { $revenue } + déficit que a regra da dívida permite { $room } − folha, escolas e hospitais, obras e juros { $committed } = { $planned }.
    No mínimo 60 % da folha: { $floor }. Fica { $kept } do plano (corte com caixa negativo ou juros acima de 10 % da receita) = { $total }.
gov-tip-services = O Estado compra tudo o que escolas, hospitais e laboratórios produzem; vira salário de professores, médicos e funcionários.
gov-tip-research = Laboratórios: o Tesouro paga { $state } por ano ({ $share } do custo, pela lei de propriedade) e as empresas pagam { $firms } do fundo delas; ao todo { $gdp }. Quanto pesquisar sai do valor que a indústria adiciona e da receita do Estado vezes o peso de "Pesquisa" nas obras públicas.
gov-tip-works = Pontos de construção pagos às obras públicas da fila, conforme chegam.
gov-tip-interest =
    Juros da dívida em mãos privadas e no exterior ({ $cost } ao ano sobre { $debt } de dívida).
    Os juros do banco central voltam ao Tesouro e não entram aqui.
gov-to-governments = A outros governos
gov-to-governments-tip = Juros e principal que o Tesouro pagou das dívidas entre governos (reparações e dívidas de guerra). Os credores e os prazos estão em Dívidas entre governos. Pagamentos por tratado ou ocupação não entram aqui: estão em Moeda e dívida, nas contas externas.
gov-from-governments = De outros governos
gov-from-governments-tip = Juros e principal que outros governos pagaram ao Tesouro pelas dívidas entre governos (reparações e dívidas de guerra). Os devedores e os prazos estão em Dívidas entre governos. Pagamentos por tratado ou ocupação não entram aqui: estão em Moeda e dívida, nas contas externas.
gov-tip-yearly = Última semana: { $week }; × 52 = { $year } ({ $gdp } do PIB).
gov-tip-spending = { $gdp } do PIB.
gov-balance = Saldo
gov-of-gdp = { $gdp } do PIB
gov-amount-gdp = { $amount } · { $gdp } do PIB
gov-tip-deficit =
    Receita { $revenue } − despesa { $spending } = déficit de { $balance } ({ $gdp } do PIB).
    O Tesouro vende títulos para cobrir a diferença; o banco central comprou { $bank } deles.
gov-tip-surplus =
    Receita { $revenue } − despesa { $spending } = superávit de { $balance } ({ $gdp } do PIB).
    O que passa da reserva vira obra pública nova.
gov-treasury = Caixa do Tesouro
gov-tip-treasury =
    Caixa: { $cash }. Reserva: { $weeks } semanas de receita média ({ $avg } por semana) = { $reserve }.
    O que passa da reserva vira obra pública.
gov-issued = Títulos vendidos ao banco central
gov-tip-issued = Moeda nova que o banco central emprestou ao Tesouro comprando títulos, na última semana × 52. Só o banco subordinado faz isso.

gov-taxes = Imposto de renda
gov-tax-rule = Regra histórica
gov-tax-fixed = Fixadas pelo governo
gov-tip-tax-rule =
    Regra de { $year }: { $base } × correção fiscal { $adjust } = { $rule }.
    A regra sobe em linha reta de 1925 a 1975. Teto de { $max } por classe.
gov-tax-adjust = Correção fiscal da regra: × { $adjust } (sobe quando a dívida custa caro, cai quando sobra caixa).

gov-elsewhere = Em outras abas
gov-elsewhere-works = Obra pública: { $n ->
    [0] fila vazia
    [1] 1 obra na fila
   *[other] { $n } obras na fila
}
gov-elsewhere-works-open = Abrir Obras
gov-elsewhere-migration = Mudança de moradia dentro do país: { $law }
gov-elsewhere-migration-open = Abrir Leis

gov-cat-0 = Infraestrutura ({ $share })
gov-cat-1 = Educação ({ $share })
gov-cat-2 = Saúde ({ $share })
gov-cat-3 = Moradia urbana ({ $share })
gov-cat-4 = Pesquisa ({ $share })
gov-tip-priority =
    Peso { $weight } de { $sum } = { $share } do dinheiro de obra nova (padrão: { $default }).
    Na fila: { $works } obras desta categoria, { $done } dos pontos entregues.
gov-works-stopped = Todos os pesos em zero: nenhuma obra pública nova.

gov-migration = Mudança de moradia dentro do país
gov-migration-both = Vale junto com a lei em vigor neste grupo.
gov-migration-open = Livre
gov-migration-restricted = Restrita
gov-migration-open-tip = Qualquer um pode se mudar para a cidade que pagar melhor.
gov-migration-restricted-tip = Só 1/4 do fluxo dentro do estado e 1/10 entre estados passam.

## Moeda e dívida
gov-prices = Preços e câmbio
gov-inflation = Inflação
gov-tip-inflation-subordinate =
    Agora { $now } ao ano; no ano passado { $last }; esperada { $expected }.
    Com banco subordinado a expectativa segue o passado e o mundo, e só um pouco a meta de { $target }.
    Moeda criada fora da regra: { $monetized } do PIB ao ano (cada ponto soma 1,5 ponto à inflação).
gov-tip-inflation-autonomous =
    Agora { $now } ao ano; no ano passado { $last }; esperada { $expected }.
    Banco autônomo: a expectativa fica ancorada na meta de { $target }.
    Moeda criada fora da regra: { $monetized } do PIB ao ano (cada ponto soma 1,5 ponto à inflação).
gov-price-level = Nível de preços (1925 = 100)
gov-tip-price-level =
    Em 1º de janeiro: { $jan }.
    Reformas monetárias (três zeros cortados): { $reforms }.
gov-exchange = Câmbio (1925 = 100)
gov-tip-exchange =
    Moeda local por unidade de referência: { $rate }. Paridade de poder de compra: { $parity }.
    Câmbio real = câmbio ÷ paridade × 100 = { $real } (acima de 100: moeda barata).
    O câmbio anda 1/26 por semana para a paridade, enfraquecido pelo prêmio de risco.
gov-central-bank = Banco central
gov-policy-rate = Taxa básica
gov-tip-rate-fixed = Fixada pelo governo em { $rate } ao ano.
gov-tip-rate-taylor =
    Regra de Taylor: juro real { $real } + inflação { $inflation } = neutra { $neutral };
    + metade da inflação acima da meta de { $target }: { $infl_term };
    + metade do hiato de utilização das fábricas: { $gap_term };
    = { $rate } (piso zero).
gov-regime = Regime em vigor
gov-regime-subordinate = Subordinado ao Tesouro
gov-regime-autonomous = Autônomo
gov-tip-regime-historical = Regra histórica: subordinado até 1990 ou até um plano de estabilização depois de inflação acima de 200 %.
gov-tip-regime-historical-since = Regra histórica: autônomo desde { $year }.
gov-tip-regime-cause-closed = Regra por causa: responde ao Tesouro. Fica autônomo no padrão-ouro, depois de uma inflação acima de 20 % que cai, ou após 12 anos com a maioria dos vizinhos autônoma; nunca em guerra.
gov-tip-regime-cause-gold = Regra por causa: autônomo desde { $year }, pelo padrão-ouro. Sair do ouro o devolve ao Tesouro; uma guerra também.
gov-tip-regime-cause-inflation = Regra por causa: autônomo desde { $year }, depois de inflação alta. Só uma guerra o devolve ao Tesouro.
gov-tip-regime-cause-region = Regra por causa: autônomo desde { $year }, seguindo os vizinhos. Só uma guerra o devolve ao Tesouro.
gov-tip-regime-autonomous = Escolhido pelo governo: segue a sua regra e não compra título novo do Tesouro.
gov-tip-regime-subordinate = Escolhido pelo governo: compra os títulos que ninguém mais compra.
gov-credit = Crédito aos bancos
gov-tip-credit =
    Dinheiro que o banco central criou e emprestou aos bancos, que o põem no fundo de investimento das empresas: { $gdp } do PIB.
    Importa porque financia fábricas e obras privadas sem tirar da poupança das famílias; retirado, o investimento cai.
gov-monetized = Moeda fora da regra
gov-tip-monetized =
    Moeda que o banco central criou além da sua regra: títulos do Tesouro que comprou porque ninguém mais comprou, ou a taxa fixada abaixo da regra. Média do último ano, em % do PIB.
    Importa porque cada ponto soma 1,5 ponto à inflação; a compra de títulos dentro da regra não conta aqui.
gov-bank-controls = Política monetária
gov-bank-historical = Histórico
gov-bank-by-cause = Por causa
gov-bank-autonomous = Autônomo
gov-bank-subordinate = Subordinado
gov-rate-rule = Regra de Taylor
gov-rate-fixed = Taxa fixada
gov-tip-rate-step = Meio ponto por clique. Mexer na taxa fixa a taxa; volte à regra pelo seletor acima.

gov-debt = Dívida pública por credor
gov-debt-home = Em casa
gov-debt-bank = Banco central
gov-debt-abroad = Exterior, moeda local
gov-debt-fx = Exterior, em dólar
gov-tip-debt-home = Poupadores e bancos do país: { $amount } ({ $gdp } do PIB, { $share } da dívida).
gov-tip-debt-bank = Títulos no banco central: { $amount } ({ $gdp } do PIB, { $share } da dívida). Os juros voltam ao Tesouro.
gov-tip-debt-abroad = Estrangeiros, em moeda do país: { $amount } ({ $gdp } do PIB, { $share } da dívida). A inflação corrói.
gov-tip-debt-fx =
    Em moeda estrangeira: { $fx } em unidades de referência × câmbio real { $real } ÷ 100 = { $amount } ({ $gdp } do PIB, { $share } da dívida).
    Não cai com a inflação do país e cresce quando a moeda perde valor.
gov-debt-total = Total
gov-debt-total-value = { $amount } · { $gdp } do PIB
gov-tip-debt-total = Soma dos quatro credores contra o PIB do último ano ({ $gdp_value }) = { $gdp }.
gov-debt-governments = À parte: a outros governos
gov-debt-governments-tip = Reparações e dívidas de guerra, feitas por tratado, fora do total acima. O valor é pelo câmbio de hoje; em Dívidas entre governos, onde estão os credores, ele aparece sem o câmbio. O que se paga por ano está no Orçamento, em "A outros governos".
gov-interest = Juros
gov-interest-paid = Juros pagos por ano
gov-tip-interest-paid =
    Última semana: { $week } × 52.
    { $revenue } da receita, { $gdp } do PIB.
gov-bond-rate = Título novo em moeda local
gov-tip-bond-rate = Metade da taxa do banco central + metade da taxa mundial corrigida pela inflação do país, + prêmio de risco.
gov-fx-rate = Título novo em dólar
gov-tip-fx-rate = Taxa mundial + prêmio de risco.
gov-cost-local = Custo médio do estoque, moeda local
gov-cost-fx = Custo médio do estoque, dólar
gov-tip-cost = O custo da dívida antiga segue a taxa de mercado em cerca de cinco anos.
gov-defaults = Calotes
gov-defaults-count = Calotes na história
gov-tip-defaults = Histórico que o prêmio de risco lê: { $history } (perde 10 % ao ano; cada calote soma 1).
gov-foreign-credit = Crédito estrangeiro
gov-excluded-until = Fechado até { $year }
gov-tip-excluded = Depois de um calote, o país fica três anos sem vender títulos no exterior.
gov-credit-open = Aberto
gov-tip-credit-open = Estrangeiros compram títulos do país.
gov-foreign-assets = Títulos de outros países
gov-tip-foreign-assets = O que os poupadores do país emprestaram a outros Estados.
gov-waiting = As contas aparecem quando o primeiro dia passar.
gov-no-player = Nenhum país para governar nesta campanha.

gov-campaign = Campanha de alfabetização de adultos
gov-campaign-offer = { $illiterate } adultos de 15 a 49 anos não leem. Uma campanha de cinco anos matricula { $enrolled } por ano, e { $readers } deles ficam alfabetizados de vez. Custa { $cost } por ano.
gov-campaign-running = Em curso, faltam { N($years, "ano", "anos") }. No último ano letivo, { $taught } adultos aprenderam a ler. Custa { $cost } por ano.
gov-campaign-note = Metade evade, metade dos que ficam passa e parte esquece sem prática (Abadzi 2003). O efeito chega no ano letivo seguinte, em janeiro.
gov-campaign-start = Começar campanha…
gov-campaign-stop = Encerrar campanha…
gov-campaign-confirm-start = Começar a campanha? Custa { $cost } por ano durante cinco anos.
gov-campaign-confirm-stop = Encerrar a campanha? Quem já aprendeu continua lendo.
gov-campaign-yes = Confirmar
gov-campaign-no = Cancelar
gov-external = Contas externas
gov-external-year = Contas externas de { $year }
gov-external-none = Ainda sem um ano cheio de contas externas: as linhas aparecem em janeiro.
gov-external-value = { $amount } · { $share } do PIB
gov-external-line = { $line }: { $amount }
gov-current-account = Conta corrente
gov-financial-account = Conta financeira
gov-tip-current = O que o país vendeu e comprou lá fora no ano, a preços-base, mais a renda e as transferências; positivo, o país ganhou divisas.
gov-tip-financial = Como o saldo se pagou: títulos vendidos ou comprados lá fora, principal recebido ou pago e investimento direto; positivo, entrou capital.
gov-external-goods = Bens
gov-external-services = Serviços e finanças dentro da união aduaneira
gov-external-interest = Juros recebidos menos pagos
gov-external-remittances = Lucros de fábricas: os de fora que vêm para casa, menos os daqui que vão para fora
gov-external-transfers = Margens do comércio e pagamentos entre tesouros (tratado, ocupação)
gov-external-bonds = Títulos vendidos menos comprados
gov-external-principal = Principal recebido menos pago
gov-external-fdi = Investimento direto que entrou menos o que saiu
gov-external-not-settled = Sem liquidar no ano

## C2: dívida privada
gov-private-debt = Dívida privada
gov-private-debt-stock = Estoque
gov-tip-private-debt-stock = O que os bancos emprestaram ao fundo de investimento das poupanças paradas, contra o PIB do último ano ({ $gdp_value }). Cresce com o empréstimo de cada semana e com o juro não pago; cai com o principal pago. É nominal: a inflação corrói o valor real e a deflação o aumenta.
gov-private-debt-rate = Juro dos empréstimos
gov-tip-private-debt-rate = O juro do título novo do governo mais o prêmio dos bancos ({ $premium }). Cada empréstimo se paga em { N($weeks, "semana", "semanas") }.
gov-private-debt-interest = Juros na última semana
gov-tip-private-debt-interest = O que o fundo pagou de juros na última semana. Volta aos poupadores, na proporção das poupanças.
gov-private-debt-principal = Principal na última semana
gov-tip-private-debt-principal = A parte do estoque que o fundo devolveu na última semana: o estoque dividido pelo prazo.
gov-private-debt-arrears = Em atraso na última semana
gov-tip-private-debt-arrears = O juro que o fundo não conseguiu pagar na última semana, por falta de caixa. Soma-se ao estoque.

## Capital estrangeiro e o freio (foreign_flow, capital_brake)
gov-foreign-capital = Capital estrangeiro
gov-foreign-here = Fábricas de fora aqui
gov-foreign-here-value = { N($levels, "nível", "níveis") } · { $share } das fábricas
gov-foreign-top = maior dono: { $country }, { N($levels, "nível", "níveis") }
gov-foreign-top-none = nenhum dono de fora
gov-tip-foreign-here = Níveis de fábrica que fundos de outros países pagaram e possuem nos estados do país, e a parte deles em todos os níveis daqui. { N($owners, "país dono", "países donos") }; { $top }. Em obra pagas de fora: { N($building, "nível", "níveis") }. Lucro que os donos guardam aqui para construir: { $retained }.
gov-foreign-abroad = Fábricas nossas lá fora
gov-foreign-abroad-value = { N($levels, "nível", "níveis") } em { N($hosts, "país", "países") }
gov-tip-foreign-abroad = Níveis que o fundo de investimento do país pagou e possui em outros países. Lucro guardado lá fora para construir: { $retained }.
gov-foreign-brake = Freio do capital
gov-foreign-brake-value = { $state } · { $used } do teto usado
gov-tip-foreign-brake = Ligado, um fundo manda para fora no máximo { $abroad } do que sobrou em casa no mês, e um país recebe no máximo { $inflow } do PIB por ano ({ $ceiling }); quem não tem espaço no mês para um nível de um tipo não o recebe. Desligado, valem os tetos largos. A barra compara o investimento direto que entrou em { $year } ({ $in }; saiu { $out }) com o teto do ano; o uso de cada mês não fica guardado.
gov-tip-foreign-brake-gap = Ligado, um país recebe no máximo { $inflow } do PIB por ano ({ $ceiling }); quem não tem espaço no mês para um nível de um tipo não o recebe. O que sai de cada fundo segue a diferença de retorno (linha abaixo), não o teto do freio. Desligado, vale o teto largo. A barra compara o investimento direto que entrou em { $year } ({ $in }; saiu { $out }) com o teto do ano; o uso de cada mês não fica guardado.
gov-foreign-by-gap = Saída pela diferença de retorno
gov-foreign-by-gap-value = até { $cap } do dinheiro livre por mês
gov-tip-foreign-by-gap = O fundo manda para fora uma parte do dinheiro livre antes das obras em casa: { $cap } vezes g / (g + h), em que g é quanto o melhor lugar lá fora rende acima de casa e h é o retorno em casa. Quanto maior a diferença, mais sai; sem diferença, nada. Nunca mais que o caixa que as obras em casa não gastaram.
gov-foreign-share-risk = Risco pela parte de fora
gov-foreign-share-risk-value = +{ $premium } ao ano pedido aqui
gov-tip-foreign-share-risk = Quanto mais das fábricas do país é de fora, mais retorno um fundo estrangeiro pede para construir aqui: a parte de fora vezes { $slope } ao ano, somado ao prêmio pelas expropriações passadas. É a concorrência com as fábricas de fora que já estão aqui e o risco político de uma presença estrangeira grande.
gov-foreign-takings = Expropriações passadas
gov-foreign-takings-value = +{ $premium } ao ano · última em { $year }
gov-tip-foreign-takings = Retorno a mais que um fundo estrangeiro pede para construir aqui porque o país já tomou fábricas de fora sem pagar. Em { $year } foram { $share } do capital estrangeiro no país. O peso de cada expropriação cai à metade a cada { $half } anos e se soma ao risco pela parte de fora.
gov-foreign-local-payout = Dividendo fica no país
gov-tip-foreign-local-payout = Ligado, do lucro de uma fábrica de fora a parte que uma fábrica nacional paga aos donos fica com os capitalistas daqui, e o dono estrangeiro leva o resto.
