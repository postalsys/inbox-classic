# The words of the windows, the same on every platform. An & marks the letter of a menu item that Alt and the letter
# choose on Windows and Linux (&& is an ampersand); the Mac leaves it out. Put it on a letter of your word, a different
# one for each item of a menu where you can.
# Português europeu. Rascunho, à espera de revisão por um falante nativo.

## The menus

menu-file = &Ficheiro
menu-edit = &Editar
menu-view = &Ver
menu-tools = Ferramen&tas
menu-message = &Mensagem
menu-help = Aj&uda
menu-layout = &Esquema
menu-sort-by = &Ordenar por
menu-text-size = &Tamanho do texto
menu-folder = &Pasta
menu-advanced = Avan&çado
menu-insert = &Inserir

## The commands of the menus, the toolbar and the tray (core/commands.toml)

cmd-new-account = &Nova conta...
cmd-exit = &Sair
cmd-sync = Enviar e &receber tudo
cmd-mark-read = Marcar c&omo lida
cmd-mark-unread = Marcar como &não lida
cmd-pictures = Transferir &imagens
cmd-about = &Acerca do Inbox Classic
cmd-new-mail = &Nova mensagem
cmd-reply = &Responder ao remetente
cmd-reply-all = Responder a &todos
cmd-forward = Reencamin&har
cmd-help = &Conteúdo
cmd-delete = &Eliminar mensagem
cmd-move = &Mover para pasta...
cmd-flag = &Sinalizar mensagem
cmd-new-folder = &Nova pasta...
cmd-rename-folder = &Mudar o nome da pasta...
cmd-delete-folder = &Eliminar pasta
cmd-empty-folder = Esva&ziar pasta
ui-empty-button = Esvaziar
cmd-accounts = &Contas...
cmd-find = &Localizar mensagem
cmd-save-as = &Guardar como...
cmd-print = &Imprimir...
cmd-print-conversation = Imprimir con&versa...
cmd-import = I&mportar mensagens...
cmd-outbox = Caixa de &Saída...
cmd-properties = P&ropriedades
cmd-mark-all-read = Marcar &todas como lidas
cmd-junk = Marcar como li&xo eletrónico
cmd-not-junk = Marcar como correio &legítimo
cmd-archive = Ar&quivar
cmd-watch-conversation = Seg&uir conversa
cmd-ignore-conversation = Ignorar con&versa
cmd-next-message = Mensagem &seguinte
cmd-previous-message = Mensagem &anterior
cmd-next-unread = Mensagem &não lida seguinte
cmd-go-to-folder = I&r para pasta...
cmd-find-in-message = Localizar ne&sta mensagem...
ui-go-to-prompt = Ir para a pasta:
ui-find-in-message-hint = Localizar nesta mensagem
ui-find-not-found = Não foi encontrado «{ $words }» nesta mensagem
cmd-next-in-conversation = Mensagem se&guinte na conversa
cmd-previous-in-conversation = Mensagem anterior na con&versa
cmd-open-all-messages = A&brir todas as mensagens
cmd-fold-all-messages = Recol&her todas as mensagens
ui-group-by-conversation = A&grupar mensagens por conversa
ui-conversation-order = &Ordem da conversa:
ui-conversation-oldest-first = Mais antiga primeiro
ui-conversation-newest-first = Mais recente primeiro
ui-thread-count = { $new ->
    [0] ({ $count })
    [one] ({ $count }, { $new } nova)
   *[other] ({ $count }, { $new } novas)
}
ui-conversation-to = para { $people }
ui-conversation-draft = Rascunho
ui-conversation-downloading = A transferir…
ui-conversation-you = Eu
ui-conversation-messages = { $count ->
    [one] { $count } mensagem
   *[other] { $count } mensagens
}
ui-conversation-unread = { $count ->
    [one] { $count } por ler
   *[other] { $count } por ler
}
ui-conversation-found-in = Encontrada em { $folder }
ui-conversation-hidden = { $count ->
    [one] Mais { $count } mensagem
   *[other] Mais { $count } mensagens
}
ui-conversation-open-message = Abrir mensagem
ui-conversation-fold-message = Recolher mensagem
ui-conversation-show-details = Mostrar detalhes
ui-conversation-hide-details = Ocultar detalhes
ui-conversation-more = Mais
ui-conversation-edit = Editar
ui-conversation-elsewhere = { $count ->
    [one] Esta conversa também tem uma mensagem noutra pasta.
   *[other] Esta conversa também tem { $count } mensagens noutras pastas.
}
ui-conversation-this-folder = &Apenas esta pasta
ui-conversation-whole = &Toda a conversa
cmd-folder-list = Lista de &pastas
cmd-layout-automatic = &Automático
cmd-layout-classic = &Clássico
cmd-layout-columns = C&olunas
cmd-sort-date = &Data
cmd-sort-from = &Remetente
cmd-sort-subject = &Assunto
cmd-sort-size = &Tamanho
cmd-sort-ascending = Ordem &crescente
cmd-sort-descending = Ordem d&ecrescente
cmd-text-size-largest = &Muito grande
cmd-text-size-larger = &Grande
cmd-text-size-medium = Mé&dio
cmd-text-size-smaller = &Pequeno
cmd-text-size-smallest = Muito peq&ueno
cmd-hide-ignored = Oc&ultar conversas ignoradas
cmd-hide-read = Ocultar mensagens &lidas
cmd-notify = &Notificar a chegada de correio
cmd-open = &Abrir o Inbox Classic
cmd-default-app = Definir como aplicação de correio &predefinida...
cmd-view-source = &Código-fonte da mensagem
cmd-inspect-message = &Inspecionar mensagem
cmd-copy-bodystructure = Copiar &BODYSTRUCTURE
cmd-copy-message-location = Copiar &localização da mensagem
cmd-download-again = &Transferir novamente a mensagem
cmd-ai-agents = &Agentes de IA...
cmd-options = &Opções...
cmd-message-rules = Regras de &mensagens...
cmd-encryption-keys = C&haves de encriptação...
cmd-create-rule-from-message = Criar re&gra a partir da mensagem...
cmd-unsubscribe = &Cancelar subscrição da lista...
cmd-select-all = Selecionar t&udo
cmd-undo = &Anular
cmd-copy = Co&piar para pasta...
cmd-address-book = &Livro de Endereços...
cmd-add-sender-to-book = A&dicionar remetente ao Livro de Endereços
cmd-import-address-book = Importar &Livro de Endereços...
cmd-export-address-book = &Exportar Livro de Endereços...
cmd-export-setup = Exportar &definições e contas...
cmd-import-setup = Importar de&finições e contas...
cmd-compose-sign = &Assinar digitalmente
cmd-compose-encrypt = &Encriptar
cmd-attach-my-key = Anexar a minha chave &pública

## The tray icon's menu

tray-check = &Verificar se há correio novo
tray-no-accounts = Ainda não há contas

## Words the windows of more than one platform share

ui-tb-create-mail = Nova mensagem
ui-tb-reply = Responder
ui-tb-reply-all = Responder a todos
ui-tb-forward = Reencaminhar
ui-tb-print = Imprimir
ui-tb-delete = Eliminar
ui-tb-junk = Lixo
ui-tb-not-junk = Não é lixo
ui-tb-archive = Arquivar
ui-tb-previous = Anterior
ui-tb-next = Seguinte
ui-previous-tip = Mensagem anterior
ui-next-tip = Mensagem seguinte
ui-tb-sync = Enviar/Receber
ui-tb-mark-read = Marcar como lida
ui-tb-mark-unread = Marcar como não lida
ui-still-running = O Inbox Classic continua em execução
ui-no-subject = (sem assunto)
ui-quoted = «{ $subject }»
ui-newest-from = Mensagem mais recente de { $sender }: { $subject }
ui-new-messages = { $count ->
    [one] { $count } mensagem nova
   *[other] { $count } mensagens novas
}
ui-outbox-waiting = { $count ->
    [one] { $count } mensagem na Caixa de Saída
   *[other] { $count } mensagens na Caixa de Saída
}
ui-outbox-waits = { $subject } aguarda na Caixa de Saída
ui-outbox-sending = A enviar { $subject }...
ui-from-account = De { $account }
ui-sign-in-refused = O início de sessão em { $account } foi rejeitado ou a sessão expirou.
ui-sign-in-again-ask = Iniciar sessão novamente no browser?
ui-sign-in-again-failed = Não foi possível iniciar sessão novamente: { $reason }
ui-unknown-reason = motivo desconhecido
ui-checking = A verificar se há mensagens novas em { $account }...
ui-done = Concluído
ui-sent-at = Mensagem «{ $subject }» enviada às { $time }
ui-draft-saved = Mensagem guardada em Rascunhos
ui-draft-not-saved = A mensagem não foi guardada em Rascunhos: { $reason }
ui-about-core = Núcleo { $version }
ui-add-account-first = Adicione primeiro uma conta de correio.
ui-add-account-first-link = Adicione primeiro uma conta de correio e depois clique novamente na ligação de e-mail.
ui-default-app-is = O Inbox Classic é a sua aplicação de correio predefinida: as ligações de e-mail abrem aqui uma nova mensagem.
ui-select-message-first = Selecione primeiro uma mensagem.
ui-store-not-opened = Não foi possível abrir a base de dados do correio.
ui-store-or-cert-not-opened = Não foi possível abrir a base de dados do correio ou o ficheiro do certificado.
ui-help-title = Ajuda do Inbox Classic
ui-help-missing = A ajuda não está incluída nesta cópia do Inbox Classic.
ui-ok = OK
ui-cancel = Cancelar
ui-close = Fechar
ui-col-subject = Assunto
ui-col-from = De
ui-col-to = Para
ui-col-received = Recebida
# the column of the glasses of a watched conversation (and the sign of an ignored one)
# a notification of new mail in a watched conversation, over who it is from
ui-watched-conversation = Conversa seguida
ui-col-sent = Enviada
ui-col-size = Tamanho
ui-col-folder = Pasta
ui-col-account = Conta
ui-col-queued = Em espera desde
ui-col-status = Estado
ui-outbox-title = Caixa de Saída
ui-outbox-status-waiting = A aguardar
ui-outbox-status-not-sent = Não enviada: { $reason }
# This message is still queued, during the grace period before an agent’s send.
ui-outbox-status-agent = Colocada em espera por um agente de IA; envio previsto para as { $time }
ui-outbox-delete-ask = Eliminar esta mensagem sem a enviar?
ui-open-link = Abrir ligação
ui-edit-link = Editar ligação...
ui-remove-link = Remover ligação
ui-insert-attachment = Inserir anexo
ui-insert-picture = Inserir imagem
ui-filter-all = Todos os ficheiros
ui-filter-pictures = Imagens
ui-filter-messages = Mensagens de correio
ui-save-attachment-as = Guardar anexo como
ui-not-sent = Não foi possível enviar a mensagem.
ui-attachment-forgotten = Escreveu «{ $word }», mas não há nenhum ficheiro anexado. Enviar a mensagem mesmo assim?
ui-send-anyway = Enviar mesmo assim
ui-go-back = Voltar
ui-not-saved = Não foi possível guardar a mensagem.
ui-saving-draft = A guardar em Rascunhos...
ui-compose-saved-at = Guardada em Rascunhos às { $time }
ui-compose-restored = Recuperada depois de o Inbox Classic ter fechado inesperadamente
ui-compose-not-saved = Não guardada em Rascunhos: { $reason }
ui-save-changes-ask = Pretende guardar as alterações a esta mensagem em Rascunhos?
ui-new-message-title = Nova mensagem
ui-link-invalid = Escreva um endereço web (https://...) ou uma ligação de e-mail (mailto:...).
ui-link-address = Endereço:
ui-hyperlink = Hiperligação
ui-hyperlink-intro = O endereço para onde o texto selecionado aponta.
ui-edit-hyperlink = Editar hiperligação
ui-edit-hyperlink-intro = O endereço de destino da ligação. Apague o endereço para remover a ligação e manter o texto.
ui-not-a-picture = Não foi possível ler esta imagem. Escolha um ficheiro PNG, JPEG, GIF ou WebP com até 10 MB.
ui-format-color = Cor do tipo de letra
ui-format-numbers = Lista numerada
ui-format-bullets = Lista com marcas
ui-format-outdent = Diminuir avanço
ui-format-indent = Aumentar avanço
ui-format-left = Alinhar à esquerda
ui-format-center = Centrar
ui-format-right = Alinhar à direita
ui-format-line = Inserir linha horizontal
ui-tb-send = Enviar
ui-tb-save = Guardar
ui-tb-attach = Anexar
ui-tb-sign = Assinar
ui-tb-encrypt = Encriptar
ui-field-keys = Chaves:
ui-field-from = De:
ui-field-to = Para:
ui-field-cc = Cc:
ui-field-bcc = Bcc:
ui-field-subject = Assunto:
ui-field-attach = Anexos:
ui-signature = Assinatura
ui-signature-hint = Adicionada às mensagens novas, respostas e reencaminhamentos desta conta.
ui-signature-not-saved = Não foi possível guardar a assinatura.
ui-all-inboxes = Todas as Caixas de Entrada
ui-all-sent = Todas as mensagens enviadas
ui-all-drafts = Todos os Rascunhos
ui-flagged-folder = Sinalizadas
ui-all-folders = Todas as pastas
ui-the-account = a conta
ui-folder-name = Nome da pasta:
ui-find-hint = Pesquisar correio
ui-find-tip = Pesquisa assuntos, remetentes, destinatários, nomes de anexos e texto das mensagens.
ui-clear-search = Limpar pesquisa
ui-no-match = Nenhuma mensagem corresponde a «{ $words }».
ui-no-match-all = A pesquisa abrange assuntos, remetentes, destinatários, nomes de anexos e texto das mensagens em todas as pastas. Verifique a ortografia ou experimente menos palavras.
ui-no-match-in = A pesquisa em { $folder } abrange assuntos, remetentes, destinatários, nomes de anexos e texto das mensagens. Verifique a ortografia ou experimente menos palavras.
ui-no-items = Não há itens nesta vista.
ui-choose-folder = Escolha uma pasta para ver as respetivas mensagens.
ui-unsubscribe = Cancelar subscrição
ui-open-in-calendar = Abrir no Calendário
ui-pictures-blocked = Algumas imagens foram bloqueadas para limitar o rastreio pelo remetente.
ui-not-shown = Não foi possível mostrar a mensagem.
ui-attachment-not-read = Não foi possível ler o anexo.
ui-attachment-not-saved = Não foi possível guardar o anexo.
ui-not-downloaded = A mensagem ainda não foi transferida.
ui-leave-list = Sair desta lista de correio?
ui-leave-one-click = O Inbox Classic vai enviar um pedido de cancelamento da subscrição para { $target }. Não será aberta nenhuma página web nem enviado nenhum e-mail.
ui-leave-mail = Para cancelar a subscrição, envie um e-mail para { $target }. O Inbox Classic prepara-o por si. Envie a mensagem para confirmar.
ui-leave-web = A página de cancelamento da subscrição da lista de correio vai abrir no seu browser ({ $target }).
ui-unsubscribing = A enviar o pedido de cancelamento da subscrição para { $target }...
ui-cannot-unsubscribe = Esta mensagem não oferece uma opção para cancelar a subscrição.
ui-unsubscribed = Pedido de cancelamento da subscrição aceite.
ui-not-unsubscribed = Não foi possível cancelar a subscrição: { $reason }
ui-list-bar = Esta mensagem é de uma lista de correio ({ $domain }).
ui-list-bar-plain = Esta mensagem é de uma lista de correio.
ui-list-bar-asked = Pediu o cancelamento da subscrição desta lista a { $date }.
ui-list-bar-came-after = Pediu o cancelamento da subscrição a { $date }, mas esta mensagem chegou mais de dois dias depois.
ui-list-bar-opened = Abriu a página de cancelamento da subscrição desta lista a { $date }.
ui-list-bar-failed = O pedido de cancelamento da subscrição falhou: { $reason }
ui-unsubscribe-ask = Cancelar subscrição…
ui-unsubscribe-again = Cancelar subscrição novamente…
ui-event-span = { $start } a { $end }
ui-event-floating = { $when } (sem fuso horário utilizável)
ui-invitation = Convite: { $title }
ui-invitation-updated = Convite atualizado: { $title }
ui-invitation-canceled = Cancelado: { $title }
ui-invitation-answer = Resposta a um convite: { $title }
ui-no-title = (sem título)
ui-organizer = Organizador: { $name }
ui-invitation-not-read = Não foi possível ler o convite.
ui-no-calendar = Não foi possível abrir o convite numa aplicação de calendário (ficheiro .ics).
ui-messages-not-changed = Não foi possível alterar as mensagens.
ui-new-folder-in-selected = A nova pasta será criada dentro da pasta selecionada.
ui-new-folder-at-top = A nova pasta será criada no nível superior da conta.
ui-folder-not-created = Não foi possível criar a pasta.
ui-folder-not-renamed = Não foi possível mudar o nome da pasta.
ui-folder-not-deleted = Não foi possível eliminar a pasta.
ui-rename-folder-intro = Introduza um novo nome para a pasta «{ $folder }».
ui-properties-of = Propriedades de { $subject }
ui-internet-headers = Cabeçalhos da Internet desta mensagem:
ui-properties-general = Geral
ui-properties-details = Detalhes
ui-properties-source-button = &Código-fonte da mensagem...
# the Message Inspector (Message > Advanced > Inspect Message, and View > Message Source): its tabs, the two views of
# its Structure tab, and the buttons of the strip under them that tells about the selected part
ui-inspector-structure = Estrutura
ui-inspector-headers = Cabeçalhos
ui-inspector-source = Código-fonte
ui-inspector-outline = Árvore
ui-inspector-wire = Servidor
# shows the names of the BODYSTRUCTURE's fields in Wire (not part of what the server sent)
ui-inspector-hints = Anotações
ui-inspector-copy-bodystructure = Copiar BODYSTRUCTURE
ui-inspector-raw = Em bruto
ui-inspector-decoded = Descodificado
ui-inspector-save-part = Guardar parte como…
ui-inspector-copy = Copiar
ui-inspector-copied = Copiado
ui-inspector-parts = Partes
ui-inspector-content = Conteúdo da parte selecionada
ui-save-messages-in = Guardar mensagens em
ui-save-message-as = Guardar mensagem como
ui-import-choose-folder = Escolha primeiro a pasta para onde importar as mensagens.
ui-add-account-title = Adicionar conta de correio
ui-accounts-title = Contas
ui-security-none = Nenhuma (não encriptada)
ui-field-required = Preencha o campo { $field }.
ui-email-invalid = O endereço de e-mail não é válido.
ui-ports-invalid = As portas são números de 1 a 65535.
ui-looking-up = A procurar as definições de { $domain }...
ui-found-none = Introduza os dados da conta fornecidos pelo seu fornecedor de e-mail.
ui-found-change = Altere estas definições se o seu fornecedor lhe tiver dado outras.
ui-found-guess = Não foram encontradas definições para este endereço. Os nomes dos servidores são apenas sugestões. Confirme-os com o seu fornecedor de correio.
ui-found-mx = O Inbox Classic reconheceu o seu fornecedor de e-mail e preencheu as definições dos servidores.
ui-found-srv = Estas definições foram encontradas nos registos DNS do seu domínio.
ui-found-autodiscover = Estas definições foram obtidas através do Microsoft Autodiscover (Exchange).
ui-found-other = Foram encontradas estas definições para este endereço.
ui-app-password-needed = Para iniciar sessão em { $provider } desta forma, use uma palavra-passe de aplicação, se a conta o permitir. Crie-a nas definições da conta no site de { $provider } e introduza-a no campo Palavra-passe do formulário seguinte.
ui-app-password-open = Abrir as instruções de { $provider } no browser?
ui-plain-warning = Sem encriptação, quem intercetar o tráfego pode ler a sua palavra-passe e as mensagens. Uma rede local, por si só, não protege a ligação. Continue apenas se a ligação estiver protegida de outra forma.
ui-continue-ask = Continuar?
ui-add-sign-in-app = Adicionar uma aplicação de início de sessão...
ui-turned-off = A opção «{ $name }» está desativada neste computador.
ui-off-here = Desativado neste computador.
ui-why = Porquê?
ui-more-sign-in = Mais opções de início de sessão...
ui-other-account = Para adicionar outra conta de e-mail, introduza o seu endereço de e-mail e o nome que os destinatários devem ver. A seguir, serão procuradas as definições do servidor.
ui-field-account-name = Nome da conta:
ui-field-name = Nome a apresentar:
ui-field-email = Endereço de e-mail:
ui-field-user = Nome de utilizador:
ui-field-password = Palavra-passe:
ui-field-imap-host = Servidor de receção (IMAP):
ui-field-imap-port = Porta IMAP:
ui-field-imap-security = Segurança IMAP:
ui-field-smtp-host = Servidor de envio (SMTP):
ui-field-smtp-port = Porta SMTP:
ui-field-smtp-security = Segurança SMTP:
ui-field-other-addresses = Outros endereços a partir dos quais envia:
ui-sign-in-not-started = Não foi possível dar início à autenticação através do browser.
ui-sign-in-in-browser = Inicie sessão em { $account } na janela do browser que se abriu e depois volte aqui.
ui-sign-in-failed = Não foi possível iniciar sessão: { $reason }
ui-account-not-saved = Não foi possível guardar a conta.
ui-start-intro = Outlook.com e Microsoft 365: inicie sessão no site da Microsoft. Para o Gmail e o Google Workspace, use uma opção Google disponível. Introduza a palavra-passe no site do fornecedor, nunca no Inbox Classic.
ui-start-intro-apps = Inicie sessão através do browser com uma das suas aplicações de início de sessão (Mais opções de início de sessão), ou adicione qualquer conta de e-mail com o seu nome e endereço abaixo.
ui-use-app-password = Usar palavra-passe de aplicação
ui-the-provider = O fornecedor de correio
ui-provider-intro = { $provider }: inicie sessão em { $email } no site do fornecedor. A sua palavra-passe não é partilhada com o Inbox Classic. Se a sua conta permitir palavras-passe de aplicação para o correio, pode criar uma nas definições de segurança. Para o Outlook.com e o Microsoft 365, tem de iniciar sessão através do browser.
ui-provider-intro-apps = { $provider }: inicie sessão em { $email } no site do fornecedor com uma das suas aplicações de início de sessão (Mais opções de início de sessão). Se a sua conta permitir palavras-passe de aplicação para o correio, pode criar uma nas definições de segurança. Para o Outlook.com e o Microsoft 365, tem de iniciar sessão através do browser.
ui-finish = Concluir
ui-logon = Início de sessão
ui-enter-password = Introduza a palavra-passe de { $account }.
ui-signs-in-with = Aplicação de início de sessão: { $app }. O início de sessão é feito no browser e a conta usa os servidores desta aplicação.
ui-keep-password = Deixe o campo da palavra-passe vazio para manter a palavra-passe atual.
ui-remove-account = Remover conta
ui-remove-account-ask = Remover esta conta do Inbox Classic? Serão eliminados os dados locais da conta, incluindo mensagens em espera na Caixa de Saída, e as credenciais guardadas. O correio no servidor mantém-se.
ui-col-email = Endereço de e-mail
ui-col-incoming = Servidor de receção
ui-type-email = Escreva o seu endereço de e-mail, nome@example.com.
ui-ai-agent = Agente de IA
ui-ai-agent-access = Acesso de agentes de IA
ui-ai-agents = Agentes de IA
ui-program-path = Programa: { $path }
ui-it-may = Ações permitidas:
ui-accounts-it-may-use = Contas permitidas:
ui-send-message-ask = Enviar a mensagem?
ui-col-name = Nome
ui-never = Nunca
ui-connect-agent = Ligar um agente de IA
ui-connect-agent-intro = Adicione esta configuração aos servidores MCP do seu agente (Claude Desktop: Settings > Developer > Edit Config):
ui-col-program = Programa
ui-col-may = Permissões
ui-col-last-used = Última utilização
ui-col-when = Quando
ui-col-what = Ação
ui-sign-in-app = Aplicação de início de sessão
ui-sign-in-apps = Aplicações de início de sessão
ui-add-sign-in-app-title = Adicionar aplicação de início de sessão
ui-preset-app-name = Aplicação de início de sessão { $provider }
ui-issuer-not-checked = não é possível verificar o emissor
ui-checking-issuer = A verificar { $issuer }...
ui-issuer-unusable = Não é possível usar o emissor: { $reason }
ui-issuer-usable = O emissor pode ser usado.
ui-sign-in-app-not-saved = Não foi possível guardar a aplicação de início de sessão: { $reason }
ui-check = &Verificar
ui-fill-in-for = Usar definições para:
ui-app-name = Nome:
ui-issuer = Emissor:
ui-client-id = ID do cliente:
ui-client-secret = Segredo do cliente:
ui-scopes = Permissões (scopes):
ui-imap-server = Servidor IMAP:
ui-smtp-server = Servidor SMTP:
ui-redirect-uri = URI de redirecionamento:
ui-sign-in-app-intro = Uma aplicação de início de sessão é um cliente OAuth que regista junto do fornecedor de correio para se autenticar através do browser. Escolha um fornecedor para preencher as definições. Depois, introduza o ID do cliente e o segredo do cliente, se o fornecedor o tiver fornecido.
ui-remove-secret = Existe um segredo do cliente guardado. Introduza um novo para o substituir ou remova o atual
ui-register-it = Registe a aplicação junto do fornecedor de correio
ui-built-in-note = A aplicação { $name } está integrada no Inbox Classic. Só pode escolher se é apresentada como opção para novas contas.
ui-client-with-secret = ID do cliente: { $client }, com segredo do cliente.
ui-client-public = ID do cliente: { $client }, cliente público (sem segredo).
ui-no-accounts = Nenhuma conta
ui-remove-sign-in-app = Remover aplicação de início de sessão
ui-remove-sign-in-app-ask = Remover a aplicação de início de sessão { $name } e o segredo do cliente guardado?
ui-sign-in-app-not-removed = A aplicação de início de sessão não foi removida. { $reason }
ui-sign-in-apps-intro = As aplicações de início de sessão permitem aceder às contas através do browser. Uma aplicação não assinalada deixa de ser apresentada como opção para novas contas. As contas que já a utilizam continuam a funcionar.
ui-col-issuer = Emissor
ui-col-used-by = Usada por
ui-options-system-default = Predefinição do sistema ({ $language })
ui-settings-general = Geral
ui-settings-reading = Leitura
ui-settings-new-mail = Correio novo
ui-settings-sending = Envio
ui-settings-default-apps = Aplicações predefinidas
ui-settings-message-list = Lista de mensagens
ui-settings-messages = Mensagens
ui-settings-encryption = Encriptação
ui-settings-language = Idioma
ui-settings-label = { $label }:
ui-apply = &Aplicar
ui-settings-sync = Sincronização
ui-sync-note = Mantenha as contas, as chaves, o Livro de Endereços, as regras e as definições iguais em todos os computadores, através de uma pasta ou de um armazenamento que lhe pertence. Tudo é encriptado com a frase de acesso da sincronização antes de sair deste computador.
ui-sync-place = Sincronizado através de:
ui-sync-status = Estado:
ui-sync-set-up = Configurar &sincronização…
ui-sync-now = Sincro&nizar agora
ui-sync-computers = Co&mputadores…
ui-sync-history = &Histórico…
ui-sync-turn-off = &Desativar sincronização…
ui-sync-what = O que sincronizar
ui-sync-what-note = As palavras-passe, as credenciais de início de sessão e as chaves privadas só são transmitidas encriptadas. Deixe de fora o que deve ficar apenas neste computador.
ui-sync-accounts = C&ontas
ui-sync-passwords = &Palavras-passe
ui-sync-sign-ins = &Inícios de sessão com Google, Microsoft e aplicações de início de sessão
ui-sync-sign-in-apps = Aplicaçõ&es de início de sessão
ui-sync-app-secrets = Se&gredos das aplicações de início de sessão
ui-sync-contacts = &Livro de Endereços
ui-sync-keys = &Chaves
ui-sync-private-keys = As suas chaves pri&vadas
ui-sync-rules = &Regras
ui-sync-trusted = Reme&tentes fidedignos
ui-sync-settings = De&finições
ui-sync-preferences = Esq&uema e visualização
ui-sync-everything = Tudo
ui-sync-some-left-out = Alguns dados ficam de fora
ui-sync-where = Onde guardar
ui-sync-folder = Uma pasta
ui-sync-folder-note = O Dropbox, o OneDrive, o iCloud Drive, o Google Drive, o Nextcloud ou o Syncthing copiam-na para os seus outros computadores.
ui-sync-bucket = Armazenamento compatível com S3
ui-sync-bucket-note = Amazon S3, Cloudflare R2, Backblaze B2, MinIO ou outro armazenamento que funcione como o S3.
ui-sync-folder-label = &Pasta:
ui-sync-folder-none = Ainda nenhuma escolhida
ui-sync-choose-folder = &Escolher…
ui-sync-choose-folder-title = Escolher a pasta de sincronização
ui-sync-endpoint = En&dpoint:
ui-sync-region = &Região:
ui-sync-bucket-name = &Bucket:
ui-sync-prefix = Pasta no b&ucket:
ui-sync-access-key = ID da &chave de acesso:
ui-sync-secret-key = Chave de acesso secre&ta:
ui-sync-next = &Seguinte
ui-sync-join-title = Aderir à sincronização
ui-sync-join-note = Este local já contém dados sincronizados. Escreva a frase de acesso da sincronização que escolheu no primeiro computador.
ui-sync-start-title = Iniciar a sincronização
ui-sync-start-note = Escolha uma frase de acesso para a sincronização. Introduza-a uma vez em cada computador que adicionar. Guarde-a num local seguro: sem ela, nenhum outro computador pode aderir.
ui-sync-name = &Nome deste computador:
ui-sync-merge-note = Os dados deste computador são combinados com os dados sincronizados. As contas e os contactos correspondentes são unidos.
ui-sync-turn-on = Ativar &sincronização
ui-sync-on = A sincronização está ativada.
ui-sync-turn-off-ask = Desativar a sincronização neste computador? Tudo fica como está, aqui e nos seus outros computadores. Este computador apenas deixa de sincronizar.
ui-sync-turn-off-button = Desativar
ui-sync-computers-title = Computadores
ui-sync-computers-note = Estes computadores sincronizam através do mesmo local. Remova um que já não utilize para interromper a sua sincronização. Os dados que sincronizou são mantidos.
ui-sync-this-computer = Este computador
ui-sync-seen = Última sincronização: { $when }
ui-sync-remove-ask = Remover «{ $name }» da sincronização? Deixa de sincronizar na próxima vez que tentar. Para voltar a sincronizá-lo, configure novamente a sincronização nesse computador.
ui-sync-loading = A ler…
ui-sync-history-title = Histórico
ui-sync-history-note = Quando há alterações em conflito de diferentes computadores, a sincronização mantém uma versão. Os valores substituídos aparecem aqui; restaure um para o voltar a utilizar. As palavras-passe, as credenciais de início de sessão e as chaves privadas não são guardadas aqui.
ui-sync-history-empty = Nenhuma alteração foi substituída.
ui-sync-history-row = Origem: { $source }, { $when }
ui-sync-restore = &Restaurar
ui-sync-restore-points = Pontos de restauro
ui-sync-restore-points-note = Os pontos de restauro guardam a configuração antes de a sincronização remover itens deste computador. Abra um para escolher o que restaurar.
ui-sync-restore-points-empty = Ainda nenhum.
ui-sync-open-point = &Abrir…
# Set Up Sync on Windows: back from its second step to the first, as a wizard's Back button
win-sync-back = &Anterior
ui-language-label = &Idioma:
ui-restart-note = Reinicie o Inbox Classic para mudar o idioma.
ui-restart-ask = Depois de reiniciar, o Inbox Classic usará o idioma { $language }. Reiniciar agora?
ui-notify-new-mail = &Notificar-me quando chegar correio novo
ui-new-folder-title = Nova pasta
ui-rename-folder-title = Mudar o nome da pasta
ui-delete-folder-question = Eliminar a pasta «{ $folder }» com as respetivas mensagens e as pastas que contém? Também será eliminada no servidor.
ui-properties = Propriedade&s
ui-account-sync = Enviar e &receber
ui-account-properties = &Propriedades...
ui-account-properties-of = Propriedades da c&onta...
ui-account-move-up = Mover para &cima
ui-account-move-down = Mover para &baixo
ui-menu-open = &Abrir
ui-menu-flag = Sinali&zar
ui-menu-view-source = Ver código-&fonte
# Context menu: the same action as cmd-unsubscribe, with its own access key.
ui-menu-unsubscribe = Cancelar su&bscrição da lista...
ui-save-attachments = Guardar anexos
ui-attachment-open = Abrir
ui-attachment-save-as = Guardar como...
ui-attachment-save-all = Guardar todos...
ui-attachment-show-in-message = Mostrar na mensagem
ui-attachments-strip = Anexos
ui-attachment-note-title = Abrir este ficheiro
ui-attachment-program-tip = A opção Abrir está desativada para este tipo de ficheiro, pois pode executar código. Guarde o ficheiro para o abrir manualmente.
ui-clear-flag = L&impar sinalizador
ui-button-move = &Mover
ui-button-copy = &Copiar
ui-find-folder = Localizar uma pasta
ui-new-folder-in = A nova pasta será criada em { $folder }.
ui-outbox-send-all = &Enviar tudo agora
ui-yes = Sim
ui-no = Não
ui-try-again = Tentar novamente
ui-remove = &Remover
ui-signature-of = Assinatura - { $account }
ui-sign-in-with = Iniciar sessão com { $provider }
ui-sign-in-in-browser-yours = Inicie sessão na sua conta na janela do browser que se abriu e depois volte aqui.
ui-browser-sign-in-server = { $server } (início de sessão no browser)
ui-dont-allow = Não permitir
ui-allow = &Permitir
ui-dont-send = Não enviar
ui-dont-unsubscribe = Não cancelar subscrição
ui-edit-first = Editar &primeiro
ui-new-address = Endereço novo
ui-turn-away = &Recusar
ui-clear-agent-log = Limpar o histórico de atividade dos agentes?
ui-clear-agent-log-detail = Isto não anula as alterações feitas pelos agentes.
ui-let-agents-connect = &Permitir que os agentes de IA se liguem ao Inbox Classic
ui-change-button = Alterar…
ui-undo-button = Anular
# Tools > AI Agents: takes back everything the selected program did in a span the user picks
ui-undo-since-button = Anular alterações…
ui-undo-since-span = Anular as alterações deste programa no período:
ui-take-back = Anular alterações
ui-rules-title = Regras de mensagens
ui-rules-intro = As regras processam as novas mensagens da Caixa de Entrada enquanto o Inbox Classic está em execução. As regras cujos critérios são satisfeitos são aplicadas pela ordem da lista. Quando uma regra move uma mensagem para fora da Caixa de Entrada, as regras seguintes deixam de se aplicar a essa mensagem.
ui-rules-none = Ainda não há regras. Clique em Nova para criar uma.
ui-rule-new = &Nova...
ui-rule-edit = &Editar...
ui-rule-delete-button = E&liminar
ui-rule-title = Regra de mensagens
ui-rule-name = Nome:
ui-rule-account = Conta:
ui-rule-all-accounts = Todas as contas
ui-rule-query = Critérios de pesquisa:
ui-rule-query-hint = Use termos de pesquisa como from:ann@example.com, subject:fatura ou list:news.example.com, tal como na caixa de pesquisa.
ui-rule-count = { $count ->
    [0] Nenhuma mensagem da Caixa de Entrada corresponde atualmente a estes critérios.
    [one] { $count } mensagem da Caixa de Entrada corresponde atualmente a estes critérios.
   *[other] { $count } mensagens da Caixa de Entrada correspondem atualmente a estes critérios.
}
ui-rule-show = M&ostrar
ui-rule-actions = Ações:
ui-rule-move = &Movê-la para:
ui-rule-mark-read = Marcá-la como &lida
ui-rule-flag = &Sinalizá-la
ui-rule-archive = &Arquivá-la
ui-rule-junk = Movê-la para Lixo Ele&trónico
ui-rule-delete = &Eliminá-la
ui-rule-quiet = &Não me notificar
ui-rule-apply-now = Aplicá-la também às mensagens que já estão na &Caixa de Entrada
ui-rule-delete-ask = Eliminar a regra «{ $name }»?
ui-create-rule = Criar regra...
ui-rules-applied = { $count ->
    [one] { $count } mensagem processada pelas suas regras
   *[other] { $count } mensagens processadas pelas suas regras
}
ui-col-rule-matches = Critérios
ui-clear-button = &Limpar
ui-how-to-connect = Como ligar um agente…
ui-agent-programs = Programas cujos agentes pediram acesso ao seu correio
ui-what-agents-did = Atividade dos agentes
ui-restart-now = &Reiniciar agora
ui-restart-later = &Mais tarde

## The Address Book (Tools > Address Book), Contact and Group Properties, Select Recipients

ui-tb-new-contact = Novo contacto
ui-tb-new-group = Novo grupo
ui-tb-properties = Propriedades
ui-tb-write-to = Escrever para
ui-menu-new-contact = Novo &contacto...
ui-menu-new-group = Novo &grupo...
ui-menu-write-to = &Escrever para
ui-menu-delete = E&liminar
ui-book-find-hint = Escreva um nome ou endereço de e-mail
ui-book-all-contacts = Todos os contactos
ui-col-phone = Telefone
ui-book-empty = O Livro de Endereços está vazio. Clique em Novo contacto para adicionar alguém, ou importe um ficheiro vCard ou CSV a partir do menu Ficheiro.
ui-book-no-match = Nenhum contacto corresponde a «{ $words }».
ui-book-delete-ask = { $count ->
    [one] Eliminar este contacto do Livro de Endereços?
   *[other] Eliminar estes { $count } contactos do Livro de Endereços?
}
ui-group-delete-ask = Eliminar o grupo «{ $name }»? Os contactos do grupo permanecem no Livro de Endereços.
ui-book-no-address = { $name } não tem endereço de e-mail.
ui-new-contact-title = Novo contacto
ui-contact-title = Propriedades de { $name }
ui-contact-first = Nome próprio:
ui-contact-last = Apelido:
ui-contact-display = Nome a apresentar:
ui-contact-nickname = Alcunha:
ui-contact-company = Empresa:
ui-contact-addresses = Endereços de e-mail:
ui-contact-address-hint = Escreva um endereço de e-mail
ui-contact-add = &Adicionar
ui-contact-set-default = Definir como &predefinido
ui-contact-default = { $address } (predefinido)
ui-contact-phones = Números de telefone:
ui-phone-home = Casa
ui-phone-work = Trabalho
ui-phone-mobile = Telemóvel
ui-phone-other = Outro
ui-contact-notes = Notas:
ui-contact-name-needed = Escreva um nome ou um endereço de e-mail para o contacto.
ui-contact-address-invalid = «{ $address }» não é um endereço de e-mail válido.
ui-contact-not-saved = Não foi possível guardar o contacto: { $reason }
ui-new-group-title = Novo grupo
ui-group-title = Propriedades de { $name }
ui-group-name = Nome do grupo:
ui-group-members = Membros:
ui-group-select-members = &Selecionar membros...
ui-group-new-member = Adicione um endereço de e-mail que não está no Livro de Endereços:
ui-group-name-needed = Escreva um nome para o grupo.
ui-group-not-saved = Não foi possível guardar o grupo: { $reason }
ui-group-members-count = { $count ->
    [0] 0 membros
    [one] { $count } membro
   *[other] { $count } membros
}
ui-select-recipients = Selecionar destinatários
ui-select-members = Selecionar membros do grupo
ui-pick-intro = Escreva um nome ou selecione-o na lista:
ui-pick-recipients = Destinatários da mensagem:
ui-pick-members = Membros do grupo:
ui-pick-to = &Para →
ui-pick-cc = &Cc →
ui-pick-bcc = &Bcc →
ui-pick-add = &Adicionar →
ui-pick-tip = Escolher destinatários do Livro de Endereços
ui-filter-address-books = Livros de endereços (vCard, CSV)
ui-filter-vcard = Ficheiros vCard
ui-book-export-name = Livro de Endereços
ui-book-imported = { $added ->
    [0] Não foi adicionado nenhum contacto
    [one] Foi adicionado { $added } contacto
   *[other] Foram adicionados { $added } contactos
}, { $skipped ->
    [0] nenhum foi ignorado.
    [one] { $skipped } ignorado por já estar no Livro de Endereços.
   *[other] { $skipped } ignorados por já estarem no Livro de Endereços.
}
ui-book-not-imported = Não foi possível importar o livro de endereços: { $reason }
ui-book-exported = { $count ->
    [0] Não foi guardado nenhum contacto em { $file }.
    [one] { $count } contacto guardado em { $file }.
   *[other] { $count } contactos guardados em { $file }.
}
ui-book-not-exported = Não foi possível guardar o livro de endereços: { $reason }
ui-code-copied = Código copiado
ui-codes-in-notifications = &Mostrar códigos de início de sessão nas notificações de correio novo
# review: new
ui-check-updates-automatically = P&rocurar atualizações automaticamente
ui-tool-unread-only = Não lidas
ui-no-unread = Não há mensagens não lidas aqui.
ui-pictures-always-sender = Transferir sempre imagens de { $sender }
ui-pictures-always-domain = Transferir sempre imagens dos remetentes com o domínio { $domain }
ui-pictures-unconfirmed = Não foi possível verificar o domínio do remetente ({ $domain }), por isso as imagens desta mensagem não são transferidas automaticamente.
ui-pictures-always-option = &Transferir imagens em todas as mensagens
ui-pictures-always-warning = Os remetentes podem então saber quando lê as mensagens deles.
ui-protection-details = &Detalhes...
ui-protection-details-title = Detalhes de segurança
ui-download-heading = Transferência
ui-download-ahead = &Transferir mensagens antecipadamente:
ui-download-ahead-recent = Últimos 30 dias, até 1 MB por mensagem
ui-download-ahead-all = Todas as mensagens
ui-download-ahead-never = Só quando são abertas
ui-download-limit = &Limite de armazenamento por conta:
ui-send-delay = Tempo &de espera antes do envio:
ui-send-delay-note = Durante a contagem decrescente, pode cancelar o envio com Anular.
ui-settings-appearance = Modo claro e escuro
ui-appearance-label = A&speto:
ui-appearance-system = Predefinição do sistema
ui-appearance-light = Claro
ui-appearance-dark = Escuro
ui-dark-messages = Mostrar as mensagens num fundo &escuro no modo escuro
ui-preview-show = Mostrar os a&nexos nas mensagens
ui-preview-show-note = Mostra imagens e as primeiras páginas dos ficheiros PDF depois do texto da mensagem. O Inbox Classic cria as pré-visualizações sem executar os scripts contidos nos ficheiros.
ui-preview-pdfs = Mostrar &ficheiros PDF nas mensagens
ui-sending-in = A enviar { $subject } dentro de { $count ->
    [one] { $count } segundo
   *[other] { $count } segundos
}
ui-send-undone = A mensagem { $subject } não foi enviada e foi reaberta para edição.
ui-send-too-late = Já não é possível anular o envio: { $subject }.
ui-outbox-status-undo = Envio previsto para as { $time }
ui-download-note = As mensagens transferidas antecipadamente abrem de imediato. Para limitar a cache, são removidos os conteúdos locais mais antigos, que podem voltar a ser transferidos ao abrir a mensagem. Os rascunhos e as mensagens abertas nesta sessão ficam de fora; o limite pode ser excedido.
ui-attachment-downloading = A transferência desta mensagem ainda não terminou. Tente novamente quando a transferência estiver concluída.
ui-trusted-senders-button = &Remetentes fidedignos...
ui-trusted-senders-title = Remetentes fidedignos
ui-trusted-senders-note = As imagens das mensagens destes remetentes são transferidas automaticamente quando o seu fornecedor de correio verifica o domínio do remetente.
ui-trusted-everyone-at = Remetentes com o domínio { $domain }
ui-trusted-senders-empty = Ainda não foram adicionados remetentes fidedignos.
ui-search-encrypted = &Pesquisar em mensagens encriptadas
ui-search-encrypted-note = Se a chave privada necessária estiver disponível, o Inbox Classic pode desencriptar neste computador as mensagens transferidas ou abertas. Pode então pesquisar no texto e ver na lista uma pré-visualização e o assunto protegido, se existir. O conteúdo desencriptado fica guardado sem encriptação no índice de pesquisa local. Os agentes de IA não podem pesquisar nesse conteúdo. Ao desativar esta opção, esse conteúdo é removido do índice.
ui-pgp-keyserver = Procurar &chaves em keys.openpgp.org
ui-pgp-keyserver-note = Ao procurar uma chave por endereço de e-mail, é consultado primeiro o domínio desse endereço. Se necessário, o endereço é enviado para keys.openpgp.org. Se procurar pela impressão digital ou pelo ID da chave, é enviado esse identificador em vez do endereço.
ui-eml-default = Abrir &ficheiros .eml com o Inbox Classic
ui-eml-default-done = O Inbox Classic abre agora os ficheiros .eml.
ui-eml-default-failed = Não foi possível definir o Inbox Classic como aplicação predefinida para ficheiros .eml: { $reason }
ui-folders = Pastas
ui-sorted-by = Ordenar por { $field }
ui-layout-label = &Esquema:
ui-columns-note = A janela é suficientemente larga para o esquema em colunas. Pode alterar o esquema em Ver > Esquema.
ui-row-unread = Não lida
ui-row-flagged = Sinalizada
ui-row-attachments = Tem anexos
ui-row-encrypted = Encriptada
ui-row-signed = Assinada
ui-row-messages = { $count ->
    [0] 0 mensagens
    [one] { $count } mensagem
   *[other] { $count } mensagens
}
ui-list-pictures = &Mostrar as imagens dos remetentes na lista de mensagens
ui-list-pictures-note = No esquema em colunas, mostra logótipos de marcas ou imagens do Livro de Endereços quando o domínio do remetente é verificado. Se não houver imagem, mostra as iniciais. Os logótipos transferidos são guardados e reutilizados em várias mensagens.
ui-card-picture = Imagem:
ui-card-picture-choose = &Escolher...
ui-picture-not-picture = Não foi possível ler este ficheiro como uma imagem PNG ou JPEG.
ui-picture-too-large = Esta imagem é demasiado grande. Escolha uma que não tenha mais de 10 MB, com largura e altura de no máximo 8000 píxeis.

## Encryption keys (Tools > Encryption Keys, Account Properties > Security, a contact's key)
ui-keys-title = Chaves de encriptação
ui-keys-intro = As suas chaves permitem assinar digitalmente as mensagens e ler o correio encriptado que recebe. As chaves dos contactos permitem verificar as respetivas assinaturas digitais e encriptar o correio que lhes envia.
ui-keys-empty = Ainda não há chaves. Clique em Nova chave para criar a sua, ou em Importar para adicionar uma chave que já tem.
ui-keys-col-name = Nome
ui-keys-col-address = Endereço
ui-keys-col-kind = Tipo
ui-keys-col-status = Estado
ui-keys-kind-own = A sua chave
ui-keys-kind-contact = Contacto
ui-keys-status-verified = { $status }, verificada
ui-keys-new = &Nova chave...
ui-keys-import = &Importar...
ui-keys-export = &Exportar...
ui-keys-backup = &Cópia de segurança...
ui-keys-verify = &Verificar...
ui-keys-new-title = Nova chave
ui-keys-new-for = Criar uma chave para:
ui-keys-new-make = &Criar chave
ui-keys-no-account = Adicione primeiro uma conta de correio. A chave será criada para os endereços dessa conta.
ui-keys-memory-only = As credenciais são guardadas apenas na memória. Uma chave privada criada ou importada agora deixa de poder ser usada após reiniciar o Inbox Classic, pois a chave que a protege não é guardada. Guarde uma cópia de segurança da chave privada.
ui-keys-backup-offer = A sua nova chave está pronta. Guardar agora uma cópia de segurança? Se este computador se perder ou for reposto, a chave só pode ser recuperada a partir de uma cópia de segurança.
ui-keys-backup-now = &Guardar uma cópia de segurança...
ui-keys-later = &Mais tarde
ui-keys-backup-title = Cópia de segurança da chave
ui-keys-backup-intro = A cópia de segurança será protegida por uma frase de acesso. Guarde o ficheiro e a frase de acesso em locais seguros separados: precisa de ambos para recuperar a chave.
ui-keys-passphrase = &Frase de acesso:
ui-keys-passphrase-again = E&screva-a novamente:
ui-keys-passphrase-differ = As frases de acesso não são iguais.
ui-keys-passphrase-short = Use uma frase de acesso com pelo menos 8 carateres.
ui-keys-backup-saved = A cópia de segurança foi guardada.
ui-keys-import-title = Importar chave
ui-keys-import-passphrase = Esta chave privada está protegida por uma frase de acesso. Escreva-a para importar a chave:
ui-keys-file-filter = Chaves OpenPGP
ui-keys-use-for = Usar esta chave para os seguintes endereços: { $addresses }? Poderá assinar digitalmente mensagens enviadas desses endereços e ler aqui o correio encriptado com a respetiva chave pública.
ui-keys-use = &Usar
ui-keys-not-now = &Agora não
ui-keys-remove-own = Remover a sua chave { $fingerprint }? Deixará de poder usá-la para desencriptar mensagens, a menos que importe novamente a cópia de segurança. O conteúdo já guardado sem encriptação não é apagado.
ui-keys-remove-contact = Remover a chave associada a { $name }? Deixará de poder usá-la para verificar assinaturas digitais ou encriptar mensagens. Outras chaves do contacto não são removidas.
ui-key-properties-title = Propriedades da chave
ui-key-names = Nomes:
ui-key-fingerprint = Impressão digital:
ui-key-status = Estado:
ui-key-created = Criada:
ui-key-expires = Expira:
ui-key-never = Nunca
ui-key-algorithm = Algoritmo:
ui-key-source = Origem:
ui-key-addresses = Endereços:
ui-key-address-verified = { $address } (verificado)
ui-key-address-not-verified = { $address } (não verificado)
ui-verify-title = Verificar chave
ui-verify-intro = Confirme a impressão digital com o titular da chave ({ $name }), pessoalmente ou por telefone. Peça-lhe que leia a impressão digital apresentada na sua aplicação. Não a compare com uma recebida por e-mail: quem pudesse substituir a chave também poderia substituir a impressão digital.
ui-verify-fingerprint = A impressão digital da chave que tem:
ui-verify-marks = { $count ->
    [0] Esta chave não tem endereços de e-mail. Pode comparar a impressão digital, mas o Inbox Classic não guarda uma confirmação de titularidade sem endereços.
    [one] Antes de confirmar, verifique se o endereço { $addresses } pertence ao titular da chave. Se a impressão digital coincidir e o endereço lhe pertencer, clique em Coincidem. Caso contrário, clique em São diferentes.
   *[other] Antes de confirmar, verifique se todos estes endereços pertencem ao titular da chave: { $addresses }. Se a impressão digital coincidir e todos os endereços lhe pertencerem, clique em Coincidem. Caso contrário, clique em São diferentes.
}
ui-verify-match = &Coincidem
ui-verify-differ = &São diferentes
ui-verify-differs = A chave que tem não corresponde à do titular indicado ({ $name }). Remova-a e peça ao titular que envie novamente a sua chave.
ui-verify-unmark = Marcar como &não verificada
ui-account-security = Segurança
ui-account-security-intro = Com uma chave, pode assinar digitalmente as suas mensagens e receber correio encriptado.
ui-account-key = &Chave para esta conta:
ui-account-key-none = Nenhuma
ui-account-key-new = &Nova chave...
ui-account-autocrypt = &Enviar a minha chave pública com as minhas mensagens (Autocrypt)
ui-contact-key = Chaves de encriptação:
ui-contact-key-use-new = Usar a &nova chave
ui-contact-key-keep = &Manter a atual
ui-recipient-keys-title = Chaves dos destinatários
ui-recipient-col-recipient = Destinatário
ui-recipient-col-key = Chave
ui-recipient-find-key = &Procurar chave
ui-recipient-remove = &Remover da mensagem
ui-send-unencrypted = Enviar &sem encriptação
ui-compose-make-key = &Criar uma chave...
ui-compose-show-keys = C&haves de encriptação...
ui-compose-encrypt-off = &Desativar a encriptação
ui-compose-keep-encrypted = &Manter encriptada
ui-setup-export-title = Exportar definições e contas
ui-setup-import-title = Importar definições e contas
ui-setup-export-intro = Escolha os dados a transferir para outro computador. O ficheiro não inclui mensagens nem a Caixa de Saída. O correio que ainda estiver no servidor poderá ser transferido no outro computador.
ui-setup-use-passphrase = &Proteger o ficheiro com uma frase de acesso
ui-setup-passphrase-note = Com uma frase de acesso, o ficheiro é encriptado e pode incluir as credenciais e chaves privadas selecionadas que estejam disponíveis. Sem ela, as credenciais e chaves privadas ficam de fora e terá de iniciar sessão novamente nas contas.
ui-setup-export-button = &Exportar...
ui-setup-file-filter = Definições e contas do Inbox Classic
ui-setup-ask-passphrase = Este ficheiro está protegido por uma frase de acesso. Escreva-a para ver o que o ficheiro contém:
ui-setup-import-intro = Escolha os dados a importar. As contas já configuradas neste computador não serão alteradas.
ui-setup-from = Guardado pelo Inbox Classic { $version } a { $date }.
ui-setup-import-button = &Importar
ui-setup-done = Concluído
ui-setup-first-run = Importar definições e contas de outro computador...
ui-first-run-other = Já utiliza o Inbox Classic noutro computador? Traga para aqui as contas e as definições desse computador.
ui-first-run-sync = Aderir à sincronização…
ui-first-run-import = Importar de um ficheiro…

ui-field-verifiers = Confiar nas verificações do remetente efetuadas por:
ui-attachment-import-key = Importar chave...
ui-book-key-known = Tem uma chave de encriptação
ui-book-key-verified = Tem uma chave de encriptação verificada
ui-keys-publish = P&ublicar...
ui-keys-publish-ask = Publicar a sua chave pública em keys.openpgp.org para que outras pessoas a possam encontrar? Endereços da chave: { $addresses }. Cada endereço tem de ser confirmado através de uma ligação enviada para esse endereço antes de poder ser encontrado numa pesquisa.
ui-keys-publish-now = Publicar
ui-keys-paste = Importar da área de &transferência
ui-keys-paste-none = A área de transferência não contém nenhuma chave OpenPGP.
ui-contact-find-key = Pro&curar chave
ui-reactions-label = Reações:
ui-reaction-open-email = Abrir o e-mail da reação
ui-reaction-show-as-email = Mostrar como e-mail
ui-reaction-when = Reação: { $when }

cmd-sign-in-again = &Iniciar sessão novamente...
