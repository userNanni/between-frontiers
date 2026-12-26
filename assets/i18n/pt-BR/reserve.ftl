# Reserva por turma e prazo do serviço (aba Forças e Agendas)
reserve-title = Reserva
reserve-trained = Reserva treinada em casa
reserve-service = Serviço de { N($months, "mês", "meses") }; a turma fica { N($years, "ano", "anos") } na reserva.
reserve-service-moving = Serviço de { N($law, "mês", "meses") } pela lei, { $now } em efeito agora (sobe 12 por ano); a turma fica { N($years, "ano", "anos") } na reserva.
reserve-no-conscription = Sem conscrição: o exército de paz é de voluntários e a reserva não recebe turmas.
reserve-mobilizable = Mobilizável em terra, na metrópole
reserve-in-service = Em serviço
reserve-total = Total
reserve-mobilizable-note = Ficam fora da soma a marinha, a aviação, as tropas coloniais e as levantadas por ordem.
reserve-col-year = Saída em
reserve-col-men = Homens
reserve-col-training = Treino
reserve-youngest-first = A mobilização chama primeiro as turmas mais novas; cada turma perde treino a cada ano fora do serviço.
reserve-service-shortening = Serviço de { N($law, "mês", "meses") } pela lei, { $now } em efeito até janeiro; a turma fica { N($years, "ano", "anos") } na reserva.
points-reason-service = Antes de mudar o prazo do serviço
service-title = Prazo do serviço militar
service-now = Hoje o serviço é de { N($months, "mês", "meses") }.
service-ask = Alterar a duração do serviço…
service-today = Hoje: { N($months, "mês", "meses") }
service-months = { N($months, "mês", "meses") }
service-bounds = Entre { $min } e { $max } meses, de 6 em 6.
service-effect-longer = O exército de paz cresce cerca de { $men } homens, ao longo de { $years } { $years ->
    [one] ano
   *[other] anos
} a partir de janeiro (a turma fica mais tempo), e custa { $cost } a mais por ano.
service-effect-shorter = O exército de paz diminui cerca de { $men } homens no janeiro seguinte e gasta { $cost } a menos por ano.
service-effect-class-longer = A meta do exército de terra em paz sobe { $men } homens, que custam { $cost } a mais por ano.
service-effect-class-shorter = A meta do exército de terra em paz cai { $men } homens, que custavam { $cost } por ano.
service-effect-class-strength = O efetivo passa de { $here } hoje para cerca de { $later } em { $januaries } janeiros.
service-effect-class-held = O orçamento de hoje só paga { $paid } homens. Sem esse teto, o efetivo passaria de { $here } hoje para cerca de { $later } em { $januaries } janeiros.
service-effect-same = Nada muda: é o prazo de hoje.
service-effect-none = Sem conscrição em efeito, o exército de paz não cresce com os meses de serviço.
service-explain = A reserva passa a receber menos homens por ano quando o serviço é mais longo; os homens a mais saem do trabalho. Um ponto de restauração é gravado antes.
service-confirm = Confirmar o novo prazo
