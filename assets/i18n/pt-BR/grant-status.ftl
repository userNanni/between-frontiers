# Concessão do estatuto de cidadão a uma comunidade colonial (CM3, Agendas)
points-reason-status = Antes de conceder o estatuto de cidadão
status-open = Conceder o estatuto de cidadão… ({ $count ->
    [one] { $n } comunidade
   *[other] { $n } comunidades
})
status-title = Conceder o estatuto de cidadão
status-basis = A metrópole dá a uma comunidade da colônia os direitos do cidadão, como a França deu aos judeus da Argélia em 1870. A comunidade perde a causa da independência e ganha uma organização leal à metrópole. Vale no 2 de janeiro seguinte e não tem volta.
status-none = Nenhuma colônia sua tem comunidade sem o estatuto.
status-states = Estados: { $list }
status-support = Apoio ao movimento
status-mobilized = Mobilização
status-mobilized-value = { $value } (exigência em { $demand } ‰, revolta em { $revolt } ‰)
status-per-mille = { $value } ‰
status-col-community = Comunidade
status-col-people = Povo
status-col-support = Apoio
status-col-organization = Organização
status-col-rival = Leal
status-col-status = Estatuto
status-citizen = cidadã
status-granted = concedido
status-granted-note = Concedido: vale em 2 de janeiro de { $year }.
status-grant = Conceder…
status-confirm-title = Conceder o estatuto de cidadão a { $community } ({ $unit })?
status-effect-cause = A comunidade passa a cidadã e perde a causa: o apoio dela ao movimento, hoje { $support }, cai devagar, à metade em { $years ->
    [one] { $years } ano
   *[other] { $years } anos
}.
status-effect-rival = Ganha organização leal: de { $before } para { $after }. Ela segura o apoio e, com a guerra, dá forças locais à metrópole.
status-effect-unit = O apoio da unidade é a soma das comunidades e muda em 2 de janeiro de { $year }.
status-effect-final = Não há volta: o estatuto não pode ser retirado.
status-confirm = Conceder o estatuto
status-units = Colônias e apoio ao movimento
status-unit-button = { $unit } · { $support }
