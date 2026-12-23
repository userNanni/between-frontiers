# Economia de guerra (EG1, Orçamento)
war-economy = Economia de guerra
war-economy-rule = Em guerra, quando um bem militar é comprado abaixo de { $short } do pedido, o Estado converte { $pace } ao mês das fábricas civis próximas, até { $ceiling } de cada uma. Os níveis ficam { N($months, "mês", "meses") } parados em conversão. Depois de { N($calm, "mês", "meses") } de paz, voltam { $pace } ao mês, com o mesmo tempo parado.
war-economy-note = O fixado vale em guerra ou em paz. Acima dele, os níveis voltam às fábricas civis. Fixar 0 % segura a indústria civil mesmo em guerra.
war-economy-fixed = Parte dos níveis civis de origem
war-economy-limits = De 0 % a 100 % dos níveis de cada fábrica civil de origem. Os níveis do Estado não se convertem.
war-economy-at-war = O país está em guerra.
war-economy-at-peace = O país está em paz.
war-economy-calm = Em paz: { $n } de { N($of, "mês", "meses") } de calma antes de os níveis voltarem.
war-economy-totals = Em conversão para a indústria militar: { N($going, "nível", "níveis") } · voltando: { $back } · convertidos: { $converted }
war-economy-retool = Reconversão desta semana: { $money } em máquinas e ferramentas, pagos pelo Tesouro.
war-economy-months = { $n ->
    [one] falta { $n } mês
   *[other] faltam { $n } meses
}
war-economy-months-span = faltam { $lo } a { N($hi, "mês", "meses") }
war-economy-levels-left = { $n } ({ $months })
war-economy-pair = { $from } → { $to }
war-economy-pairs-note = Os níveis em conversão ficam parados, e os empregados vão ao mercado de trabalho. Os convertidos voltam à fábrica de origem na paz.
war-economy-pairs = Por par de fábricas, civil → militar
war-economy-sources = na origem { $n }
war-economy-going = em conversão { $levels }
war-economy-back = voltando { $levels }
war-economy-converted = convertidos { $n }, que voltam na paz
