## Painel do estado: o estado clicado no mapa, com o país acima
state-panel-country = { $country } ›
state-panel-up = Voltar ao país
state-panel-none = A simulação não roda este estado.
state-panel-colony = Colônia
state-panel-gdp = PIB (estimado)
state-panel-gdp-note = parte do PIB do país pela renda das famílias
state-panel-income = Renda por pessoa
state-panel-income-own-food = { $food } disso é comida que plantam para si
state-panel-hand-pay = Um braço ganha { $land } por semana no campo e { $town } na cidade. A fazenda compara a máquina com o que o campo paga no país todo, na média de um ano.
state-panel-urban = Urbanização
state-panel-buildings = Prédios: { N($levels, "nível", "níveis") } ({ $state } do Estado), produção de { $output } por ano
state-panel-switch-month = Os prédios deste estado reveem os métodos em { $month } (troca gradual).
state-panel-no-buildings = Nenhum prédio.
state-panel-plant = { N($levels, "nível", "níveis") } · { $workers } empregados
state-panel-more = e mais { $n } tipos de prédio (Economia › Prédios)
state-panel-works = Em obra aqui: { $public } públicas, { $private } privadas
state-panel-deposits = Jazidas conhecidas
state-panel-no-deposits = Nenhuma jazida conhecida.
state-panel-deposit = { $resource } { $size }/5
state-panel-employed = Ocupados em prédios e no Estado
state-panel-employed-share = { $share } da força de trabalho
state-panel-subsistence = Na roça própria
state-panel-subsistence-note = camponeses sem emprego em prédio, que vivem do que plantam
state-panel-unemployment = Desemprego (sem os camponeses)
state-panel-unemployment-note = { $n } sem emprego, entre quem não é camponês
state-panel-search = Buscar prédio neste estado
state-panel-search-none = Nenhum prédio com esse nome aqui.
state-panel-owned = do Estado: { $levels ->
    [1] 1 nível
   *[other] { $levels } níveis
}; o lucro ou o prejuízo é do Tesouro
state-panel-close = Fechar os níveis do Estado…
state-panel-close-what = Fecha { $levels ->
    [one] o nível
   *[other] os { $levels } níveis
} do Estado de { $building } aqui: os empregados perdem o posto e o Tesouro deixa de receber o lucro, ou de cobrir o prejuízo. Não se desfaz; um ponto de restauração é salvo antes, se os Ajustes pedirem.
state-panel-close-yes = Fechar os níveis estatais
state-panel-close-no = Manter
# A resistência na terra ocupada.
state-panel-resistance = Resistência contra { ART($by) }
state-panel-resistance-support = Apoio do povo
state-panel-resistance-armed = Combatentes armados
state-panel-resistance-week = Na última semana, as emboscadas mataram ou feriram { $occupier } da guarnição, e a resistência perdeu { $fighters }.
state-panel-resistance-note = O apoio segue a hostilidade do povo ao ocupante, aos poucos, e só uma parte dos que apoiam pega em armas. Cada combatente pede mais guarnição.
# A falta de braços (EW1).
state-panel-uniform = De farda, pelo ofício que deixaram
state-panel-uniform-others = Outros ofícios
state-panel-uniform-note = Entre parênteses, a parte de cada ofício do estado que está de farda.
state-panel-scarcity = Falta de braços
state-panel-scarcity-manual = Vagas braçais vazias
state-panel-scarcity-manual-note = { $empty } de { $places } vagas de trabalhador rural e de operário
state-panel-scarcity-factor = Salário pela falta de braços
state-panel-scarcity-wage = Parte do salário
state-panel-scarcity-wage-note = Quanto do valor produzido vira salário, do prédio que paga menos ao que paga mais: sem a falta de braços e com ela.
state-panel-scarcity-relative = Salário contra a média do país
state-panel-scarcity-relative-note = × 1 é a média do país, com as colônias. É este salário que o investidor e a troca de método pesam aqui: acima da média, prédio que emprega muita gente rende menos e máquina compensa mais cedo.
state-panel-scarcity-pull = Atração sobre quem migra no país
state-panel-scarcity-pull-note = A imigração de fora segue as vagas braçais do território inteiro, não só deste estado.
state-panel-scarcity-none = Nenhuma vaga vazia nos prédios daqui.
state-panel-scarcity-by-prof = Vagas vazias por profissão
state-panel-scarcity-closed = Prédio novo que peça profissão com { $limit } ou mais de vagas vazias não tira gente dos outros: só abre se houver gente parada que baste.
