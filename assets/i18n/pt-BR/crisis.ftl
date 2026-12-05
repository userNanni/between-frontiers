# Crise e declaração (fase 5, fatia B), nas Agendas.

crisis-section = Crises e guerras
crisis-list = { $by } exige { $article ->
    [o] do
    [a] da
    [os] dos
    [as] das
   *[other] de
} { $target } · { $stage }
crisis-title = { $by } exige { $article ->
    [o] do
    [a] da
    [os] dos
    [as] das
   *[other] de
} { $target }
crisis-stage-answer = cabe a nós responder
crisis-stage-waiting = esperando a resposta
crisis-stage-decide = recusada: cabe a nós declarar ou recuar
crisis-stage-refused = recusamos: o outro lado decide
crisis-stage-accepted = aceita: vira tratado na semana que vem
crisis-deadline = { $count ->
    [one] Falta { $left } semana; sem resposta, conta como recusa
   *[other] Faltam { $left } semanas; sem resposta, conta como recusa
}
crisis-takes-union = O país inteiro: { $country } deixa de existir
crisis-takes-states = Estados: { $list }
crisis-takes-money = Dinheiro: { $money }
crisis-takes-nothing = Nenhuma cláusula ainda
crisis-no-cause = Sem motivo reconhecido: a exigência fica registrada como sem casus belli.
crisis-cause-breach = Casus belli: o alvo rompeu um acordo com você.
crisis-cause-claim = Casus belli: você reivindica território que o alvo detém.
crisis-cause-entry = Casus belli: um marco de guerra da entrada histórica do seu país, ainda não alcançado.
crisis-no-cause-cost = Sem casus belli, a exigência custa reputação geral de { $reputation } do seu PIB, como uma quebra de acordo, e soma { $grudge } ao rancor dos outros contra você.
crisis-grudge-now = Rancor dos outros países contra você agora: { $grudge }. Ele entra nas relações e cai um pouco a cada mês.
crisis-weighing = Como o alvo pesa
crisis-force = Força em terra, de quem exige sobre a do alvo
crisis-force-value = { $ratio } ({ $by } contra { $target } homens)
crisis-share = Parcela do país pedida
crisis-needed = Força que faria ceder
crisis-needed-never = nunca: é existencial
crisis-yields = Resposta esperada: cede
crisis-refuses = Resposta esperada: recusa
crisis-third-parties = Quem entraria e por qual cláusula
crisis-accept = Aceitar…
crisis-refuse = Recusar…
crisis-accept-confirm = Aceitar executa as cláusulas como tratado na semana que vem. Antes, fica salvo um ponto de restauração.
crisis-refuse-confirm = Recusar devolve a decisão a quem exigiu: declarar guerra ou recuar. Antes, fica salvo um ponto de restauração.
crisis-declare = Declarar guerra…
crisis-back-down = Recuar…
crisis-declare-confirm = A guerra não se desfaz. Antes, fica salvo um ponto de restauração.
crisis-back-down-confirm = Recuar fecha a crise sem nada. Antes, fica salvo um ponto de restauração.
crisis-confirm = Confirmar
crisis-cancel = Voltar
crisis-war-line = Em guerra: { $a } contra { $b }, desde { $year }
crisis-blocked-war = Já estamos em guerra com este país.
crisis-blocked-open = Já há uma crise aberta com este país.
crisis-demand-title = Exigir de outro país
crisis-demand-from = Exigir { $article ->
    [o] do
    [a] da
    [os] dos
    [as] das
   *[other] de
} { $country }…
crisis-demand-pick-target = Selecione no mapa o país de quem exigir, ou escolha pelo nome.
crisis-demand-of = { $article ->
    [o] Do
    [a] Da
    [os] Dos
    [as] Das
   *[other] De
} { $country }
crisis-demand-clauses = O que exigir
crisis-demand-union = O país inteiro (anexação)
crisis-demand-states = Estados a ceder
crisis-demand-payment = Pagamento único, % do PIB do alvo
crisis-demand-tribute = Tributo por ano, % do PIB do alvo
crisis-demand-of-gdp = Em porcentagem do PIB do ano passado do país que recebe a exigência
crisis-demand-deadline = Prazo para responder: { $weeks } semanas
crisis-demand-review = Revisar a exigência
crisis-demand-confirm = Enviar a exigência a { $country }?
crisis-demand-final = Recusada, cabe a nós declarar guerra ou recuar. Antes de enviar, fica salvo um ponto de restauração.
crisis-demand-send = Enviar a exigência
crisis-share-all = o país inteiro
crisis-third-parties-off = Sem acordos em vigor nesta campanha: ninguém é chamado (os acordos estão desligados nas regras).
crisis-third-parties-none = Nenhum acordo em vigor chama terceiros nesta crise.
crisis-agreement = { $name }, { $year }
crisis-duty-defend = { $party } — defesa ({ $agreement }) — { $article ->
    [o] com o
    [a] com a
    [os] com os
    [as] com as
   *[other] com
} { $partner }
crisis-duty-attack = { $party } — ofensiva ({ $agreement }) — { $article ->
    [o] com o
    [a] com a
    [os] com os
    [as] com as
   *[other] com
} { $partner }
crisis-duty-neutral = { $party } — neutralidade ({ $agreement }): não entra contra { $partner }
crisis-duty-not-attack = Declarar quebra a não agressão { $article ->
    [o] com o
    [a] com a
    [os] com os
    [as] com as
   *[other] com
} { $partner } ({ $agreement })
crisis-duty-suspended = suspensa: o parceiro quebrou o acordo antes
crisis-duty-barred = barrada: uma neutralidade impede
call-title = { $ally } chama: { $enemy } o atacou
call-by = Pelo acordo: { $agreement }
call-deadline = { $count ->
    [one] Falta { $left } semana; sem resposta, conta como honrar
   *[other] Faltam { $left } semanas; sem resposta, conta como honrar
}
call-honour-means = Honrar
call-honour-what = entrar na guerra: reserva chamada e custo semanal
call-refuse-means = Não honrar
call-refuse-what = a quebra fica registrada, e custa { $price } (um ano das forças)
call-honour = Honrar…
call-refuse = Não honrar…
call-honour-confirm = Honrar entra na guerra e não se desfaz. Antes, fica salvo um ponto de restauração.
call-refuse-confirm = Não honrar grava a quebra do acordo. Antes, fica salvo um ponto de restauração.

crisis-coerced = Quem exige pode coagir: tem segundo golpe garantido e o alvo não. No periférico, a vantagem nuclear dele soma à força; o existencial o alvo não cede nunca.
crisis-nuclear-term = Vantagem nuclear somada à força
crisis-deterred = O alvo tem segundo golpe garantido e quem exige não: a vantagem nuclear do alvo é descontada da força de quem exige.
crisis-declare-blocked = A declaração está bloqueada: o alvo (ou quem o protege por cláusula de defesa) tem segundo golpe garantido, e você não. Contra ele, o teto é a crise; só resta recuar.
## IA13 e FN12: como a IA lê a crise
crisis-ai = Como a IA lê a crise
crisis-ai-reach = Força alcançável { $by_article ->
    [o] do
    [a] da
    [os] dos
    [as] das
   *[other] de
} { $by } sobre { $target_article ->
    [o] o { $target }
    [a] a { $target }
    [os] os { $target }
    [as] as { $target }
   *[other] { $target }
}
crisis-ai-marks = A IA declara depois da recusa a partir de { $war }; abaixo disso, recua.
crisis-ai-marks-mobilise = A IA declara depois da recusa a partir de { $war }, e as partes que ela joga mobilizam enquanto a crise espera a partir de { $mobilise }.
crisis-ai-tip = A força de combate de quem exige, com quem entraria do lado dele, sobre a do alvo com quem entraria do lado do alvo. A de quem exige conta inteira contra um vizinho ou entre duas potências, e só em parte contra um país distante. A IA confere a crise no dia 1 de cada mês.
crisis-ai-mobilized = As forças { $article ->
    [o] do
    [a] da
    [os] dos
    [as] das
   *[other] de
} { $country } estão mobilizadas: a força passa de { $mobilise }.
crisis-ai-mobilized-stands-down = As forças { $article ->
    [o] do
    [a] da
    [os] dos
    [as] das
   *[other] de
} { $country } estão mobilizadas, mas a força caiu abaixo de { $mobilise }: desmobilizam no próximo mês, fora de guerra.
crisis-ai-will-mobilise = As forças { $article ->
    [o] do
    [a] da
    [os] dos
    [as] das
   *[other] de
} { $country } mobilizam no próximo mês: a força passa de { $mobilise }.
crisis-ai-not-mobilized = As forças { $article ->
    [o] do
    [a] da
    [os] dos
    [as] das
   *[other] de
} { $country } não mobilizam: a força fica abaixo de { $mobilise }.
crisis-ai-overwhelming = mais de { $x }
crisis-no-troops = o alvo não tem tropas
