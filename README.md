# Meu Fluxo

Aplicativo desktop para controle pessoal de recebimentos e pagamentos, com interface em português do Brasil. Funciona **100% local e offline**: os dados ficam em um banco SQLite no próprio computador, sem nuvem, sem cadastro, sem telemetria, sem integração bancária e sem inteligência artificial.

## Recursos

- **Dashboard mensal** com saldo previsto, totais a receber e a pagar, valores já realizados, pendências, atrasos e próximos compromissos.
- **Recebimentos e Pagamentos** com busca, filtros por status, categoria e período, além de criação, edição, conclusão e exclusão.
- **Recorrências** mensais e anuais, com data final opcional, geração automática de ocorrências futuras e edição isolada (exceção) ou de toda a série.
- **Calendário mensal** com visualização dos compromissos por dia.
- **Histórico completo** pesquisável e ordenável.
- **Relatórios** por período, comparativo mensal, resumo por categoria, saldo previsto e realizado, com exportação CSV.
- **Lembretes locais** via notificações nativas do sistema operacional, com som suave, janela de confirmação de ciência em primeiro plano e adiamento de 10 minutos até o clique em “Dar ciência”.
- **Categorias personalizáveis** com nome, tipo e cor.
- **Backup e restauração** com verificação de integridade, manifesto SHA-256, backup automático diário e retenção configurável. Antes de restaurar, um backup de segurança do estado atual é criado automaticamente.
- **Tema claro e escuro**, executável com bandeja do sistema e instância única.

## Tecnologia

- Rust (workspace com biblioteca de domínio `core` e aplicativo Tauri `src-tauri`)
- Tauri 2
- SQLite embutido via `rusqlite` com feature `bundled`
- HTML, CSS e JavaScript puro com ES Modules, sem bundler e sem dependências de frontend em tempo de execução

## Estrutura

```text
meu_fluxo/
├─ core/                  # Domínio, banco SQLite, migrações, serviços, relatórios e testes
├─ src-tauri/             # Aplicativo desktop, comandos IPC, bandeja, notificações e backup
├─ src/
│  ├─ index.html          # Entrada do frontend
│  ├─ assets/             # Logotipo SVG
│  ├─ styles/main.css     # Estilos (temas claro e escuro)
│  └─ js/                 # main, páginas, componentes, serviços e utilitários
├─ Cargo.toml
├─ package.json
└─ README.md
```

## Dados e privacidade

- O banco fica na pasta de dados do aplicativo, com o identificador `br.com.meufluxo.desktop`:
  - Windows: `%APPDATA%\br.com.meufluxo.desktop\meu_fluxo.sqlite3`
  - Linux: `~/.local/share/br.com.meufluxo.desktop/meu_fluxo.sqlite3`
- Os caminhos exatos aparecem em **Configurações → Dados e privacidade**.
- Backups automáticos são gravados por padrão em `backups/` dentro da pasta de dados.
- Nenhum dado sai do computador: não há chamadas de rede, telemetria ou serviços de terceiros.
- O backup manual e a restauração usam o seletor nativo de pastas/arquivos do sistema.

## Requisitos de desenvolvimento

- Rust estável (edition 2021)
- Node.js 20 ou superior (apenas para o CLI do Tauri via npm)
- Dependências de sistema do Tauri 2 para o seu sistema operacional
  - **Windows:** Microsoft Visual Studio Build Tools com a carga de trabalho “Desenvolvimento para desktop com C++” e Windows SDK. O WebView2 é usado para renderizar a interface (normalmente já presente no Windows 10/11; os instaladores podem provisioná-lo).
  - **Linux:** bibliotecas WebKitGTK e dependências listadas na documentação do Tauri 2.

## Desenvolvimento

```bash
npm install
npm run dev
```

O frontend é servido diretamente de `src/`; não existe etapa de build de JavaScript ou CSS.

## Testes e verificação

```bash
cargo test -p meu_fluxo_core
cargo check --workspace
```

A suíte cobre utilitários de datas/valores, categorias, criação e edição de compromissos, dashboard, filtros, conclusão e atrasos, recorrências (incluindo fim de mês e 29 de fevereiro), backup/restauração, retenção, lembretes e relatórios/CSV.

## Gerar o aplicativo para Windows

Execute os comandos em um Windows com Rust (toolchain MSVC), Node.js e Build Tools instalados:

```powershell
npm install
npm run build:windows
```

Saídas esperadas em `target\release\`:

- Executável: `target\release\meu-fluxo.exe`
- Instalador NSIS: `target\release\bundle\nsis\Meu Fluxo_0.1.0_x64-setup.exe`
- Instalador MSI: `target\release\bundle\msi\Meu Fluxo_0.1.0_x64_en-US.msi`

Os nomes dos instaladores podem variar conforme a versão do CLI do Tauri e o idioma do MSI. Também é possível usar `npm run build` para gerar os pacotes padrão da plataforma atual.

### Build automatizado no GitHub Actions

O workflow `.github/workflows/build-windows.yml` compila o executável, o instalador NSIS e o MSI em um runner `windows-latest`. Ele pode ser iniciado manualmente em **Actions → Build Windows installers → Run workflow** ou automaticamente ao publicar uma tag `v*`. Os artefatos ficam disponíveis no próprio workflow.

### Observações de empacotamento

- O executável precisa ser gerado no Windows para incluir o runtime e o formato PE corretos (`meu-fluxo.exe`). Não é possível produzir o instalador NSIS/MSI confiável diretamente em Linux sem uma cadeia de compilação cruzada completa e ambiente Windows.
- O perfil `release` usa otimização de tamanho, LTO, `codegen-units = 1` e remoção de símbolos.
- Para assinar digitalmente o executável e os instaladores, configure um certificado de assinatura de código no CLI/pipeline após a geração.
- O aplicativo usa `identifier = "br.com.meufluxo.desktop"`; mantenha esse identificador para preservar a localização dos dados entre atualizações.

## Primeiro uso

1. Abra o aplicativo e escolha o tema em **Configurações**.
2. Revise as categorias padrão e crie as suas.
3. Escolha a pasta de backups automáticos, se desejar ativá-los, e defina a retenção (1 a 100 arquivos).
4. Cadastre um recebimento ou pagamento pelo botão **Novo compromisso**.
5. Para compromissos recorrentes, escolha a frequência e, opcionalmente, a data final. As ocorrências futuras são geradas automaticamente.
6. Marque um compromisso como recebido/pago informando a data real; o histórico e os relatórios passam a considerar o valor como realizado.
