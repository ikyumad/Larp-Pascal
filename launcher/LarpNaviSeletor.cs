// Larp-Navi Seletor.exe - launcher para a Steam que deixa escolher as configuracoes a cada vez.
// Mostra os mesmos 3 passos do "Jogar - RDNA1 v8 XeSS (Escolher Qualidade).cmd" (preset, upscaler, frame gen;
// com o upscaler [7] TAAU nativo o passo 3 some e o FG fica desligado, como no .cmd). "Jogar" aplica a escolha
// exatamente como o .cmd (settings.ini/settings.mode com o backup em settings.rdna1.ini, user.env) e roda
// bin\launch.ps1 escondido; espera o jogo fechar e devolve o codigo de saida (codigo comum em LarpNaviCore.cs).
// Passo extra "Mouse e teclado" (nao existe no .cmd): Ligado (padrao) ou Desligado (acrescenta LARP_KBM=0 ao user.env).
// A ultima escolha fica em "Larp-Navi Seletor.ini", ao lado do exe (na 1a vez: 2 / 8 / 1, mouse e teclado ligados).
// Log: logs\larp-navi-seletor.log. Sem game-dir.txt valido (primeira vez), pede antes a pasta do jogo e grava o
// game-dir.txt (como o configure.cmd).
//
// Teclado: setas/Tab navegam, Enter = Jogar, Esc = sair, Backspace = voltar um passo.
// Controle (XInput, xinput1_4.dll): direcional/analogico navegam, A ou Start = Jogar, B = voltar um passo
// (no passo 1, sai), Back/View = sair.
//
// Opcao escondida (teste, nao abre o jogo nem muda a ultima escolha):
//   "Larp-Navi Seletor.exe" --dry-run <arquivo-user.env> [<pasta-data-7952987A>] --choices 2/8/1 [--sem-mouse]
//   escreve o user.env que seria gerado em <arquivo>; com a pasta, aplica tambem a troca do settings.ini nela.
//   Escreve no stdout a mesma linha "[dry-run] ..." que o .cmd escreve com --dry-run (com --sem-mouse, mais
//   " MouseTeclado=Desligado" no fim).
// "Larp-Navi Seletor.exe" --sem-mouse abre com "Mouse e teclado: Desligado" ja marcado.
//
// Compilar: launcher-src\build.cmd.
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Text;
using System.Windows.Forms;

[assembly: AssemblyTitle("Larp-Navi Seletor")]
[assembly: AssemblyProduct("Larp-Navi")]
[assembly: AssemblyDescription("GTA VI Larp-Navi: escolhe preset, upscaler e frame gen e abre o jogo")]
[assembly: AssemblyVersion("1.0.0.0")]
[assembly: AssemblyFileVersion("1.0.0.0")]

static class Seletor
{
    const string ExeName = "Larp-Navi Seletor.exe";
    const string LogName = "larp-navi-seletor.log";
    const string ArquivoUltima = "Larp-Navi Seletor.ini";

    [DllImport("user32.dll")]
    static extern bool SetProcessDPIAware();

    static string Cabecalho(Escolha e)
    {
        return "# Gerado automaticamente pelo Larp-Navi Seletor.exe (escolhas do seletor RDNA1 v16: " + e.Codigo + ")";
    }

    [STAThread]
    static int Main(string[] args)
    {
        if (args.Length >= 1 && args[0] == "--dry-run") return DryRun(args);

        bool semMouseArg = LarpCore.TirarSemMouse(ref args);
        string root = LarpCore.PastaDoExe();
        string ultimaPath = Path.Combine(root, ArquivoUltima);
        try { SetProcessDPIAware(); } catch { }
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        if (!LarpCore.GarantirPastaDoJogo(root)) return 0;

        Escolha escolha;
        Escolha inicial = LerUltima(ultimaPath);
        if (semMouseArg) inicial = new Escolha(inicial.Preset, inicial.Upscaler, inicial.Fg, true);
        using (var form = new SeletorForm(inicial))
        {
            Application.Run(form);
            escolha = form.Resultado;
        }
        if (escolha == null) return 0;

        SalvarUltima(ultimaPath, escolha);
        return LarpCore.Jogar(root, ExeName, LogName, Cabecalho(escolha), escolha, args);
    }

    static int DryRun(string[] args)
    {
        try
        {
            string env = null, data = null, choices = null;
            bool semMouse = false;
            for (int i = 1; i < args.Length; i++)
            {
                if (args[i] == "--choices" && i + 1 < args.Length) choices = args[++i];
                else if (args[i] == LarpCore.ArgSemMouse) semMouse = true;
                else if (env == null) env = args[i];
                else if (data == null) data = args[i];
                else throw new ArgumentException("argumento a mais: " + args[i]);
            }
            if (env == null || choices == null)
                throw new ArgumentException("uso: --dry-run <arquivo.env> [<pasta data\\7952987A>] --choices 2/8/1");
            Escolha e = Escolha.Parse(choices);
            if (semMouse) e = new Escolha(e.Preset, e.Upscaler, e.Fg, true);
            if (data != null) LarpCore.ApplySettings(Path.GetFullPath(data), e.PresetMode);
            LarpCore.WriteEnv(Path.GetFullPath(env), LarpCore.EnvLines(e, Cabecalho(e)));
            Console.WriteLine("[dry-run] Preset=" + e.PresetMode + " ConsoleArg=" + e.ConsoleArg + " Upscaler=" + e.XessLabel + " FG=" + e.FgLabel + (e.SemMouse ? " MouseTeclado=Desligado" : ""));
            return 0;
        }
        catch (Exception ex)
        {
            Console.Error.WriteLine("dry-run: " + ex.Message);
            return 2;
        }
    }

    static Escolha LerUltima(string path)
    {
        int p = 2, u = 8, f = 1;
        bool semMouse = false;
        try
        {
            if (File.Exists(path))
            {
                foreach (string linha in File.ReadAllLines(path))
                {
                    string[] kv = linha.Split(new[] { '=' }, 2);
                    int v;
                    if (kv.Length != 2 || !int.TryParse(kv[1].Trim(), out v)) continue;
                    switch (kv[0].Trim().ToLowerInvariant())
                    {
                        case "preset": if (v >= 1 && v <= 3) p = v; break;
                        case "upscaler": if (v >= 1 && v <= 8) u = v; break;
                        case "fg": if (v >= 0 && v <= 7) f = v; break;
                        case "mouse": if (v == 0 || v == 1) semMouse = v == 0; break;
                    }
                }
            }
        }
        catch { }
        return new Escolha(p, u, f, semMouse);
    }

    static void SalvarUltima(string path, Escolha e)
    {
        try
        {
            File.WriteAllText(path,
                "; Ultima escolha do Larp-Navi Seletor.exe (teclas do \"Jogar - RDNA1 v8 XeSS (Escolher Qualidade).cmd\")\r\n" +
                "preset=" + e.Preset + "\r\nupscaler=" + e.Upscaler + "\r\nfg=" + e.Fg + "\r\nmouse=" + (e.SemMouse ? 0 : 1) + "\r\n",
                Encoding.ASCII);
        }
        catch { }
    }
}

sealed class Opcao
{
    public readonly string Tecla, Titulo, Detalhe;
    public Opcao(string tecla, string titulo, string detalhe) { Tecla = tecla; Titulo = titulo; Detalhe = detalhe; }
}

sealed class Tema
{
    public static readonly Color Fundo = Color.FromArgb(18, 20, 26);
    public static readonly Color Painel = Color.FromArgb(29, 32, 41);
    public static readonly Color Item = Color.FromArgb(38, 42, 53);
    public static readonly Color Destaque = Color.FromArgb(236, 64, 122);
    public static readonly Color DestaqueFraco = Color.FromArgb(92, 38, 62);
    public static readonly Color Texto = Color.FromArgb(242, 243, 246);
    public static readonly Color TextoFraco = Color.FromArgb(160, 168, 182);
    public static readonly Color TextoApagado = Color.FromArgb(96, 103, 116);

    public readonly float Escala;
    public readonly Font Titulo, Subtitulo, Passo, Cabecalho, ItemTitulo, ItemDetalhe, Normal, Botao;

    public Tema(float escala)
    {
        Escala = escala;
        Titulo = Px("Segoe UI Semibold", 26);
        Subtitulo = Px("Segoe UI", 15);
        Passo = Px("Segoe UI Semibold", 13);
        Cabecalho = Px("Segoe UI Semibold", 18);
        ItemTitulo = Px("Segoe UI Semibold", 17);
        ItemDetalhe = Px("Segoe UI", 14);
        Normal = Px("Segoe UI", 15);
        Botao = Px("Segoe UI Semibold", 19);
    }

    Font Px(string nome, float px) { return new Font(nome, px * Escala, GraphicsUnit.Pixel); }

    public int S(float v) { return (int)Math.Round(v * Escala); }

    public static GraphicsPath Arredondado(Rectangle r, int raio)
    {
        var g = new GraphicsPath();
        int d = Math.Max(1, raio * 2);
        g.AddArc(r.X, r.Y, d, d, 180, 90);
        g.AddArc(r.Right - d, r.Y, d, d, 270, 90);
        g.AddArc(r.Right - d, r.Bottom - d, d, d, 0, 90);
        g.AddArc(r.X, r.Bottom - d, d, d, 90, 90);
        g.CloseFigure();
        return g;
    }
}

// Uma coluna = um passo do .cmd: titulo + lista de opcoes, uma escolhida.
sealed class Coluna : Control
{
    public const int AlturaCabecalho = 64, AlturaItem = 58;

    readonly Tema tema;
    readonly string passo, titulo;
    public readonly Opcao[] Opcoes;
    int selecionado;
    bool travada;
    string nota = "";

    public event EventHandler Mudou;

    public Coluna(Tema tema, string passo, string titulo, Opcao[] opcoes, int selecionado)
    {
        this.tema = tema; this.passo = passo; this.titulo = titulo; Opcoes = opcoes;
        this.selecionado = Math.Max(0, Math.Min(opcoes.Length - 1, selecionado));
        SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer |
                 ControlStyles.ResizeRedraw | ControlStyles.Selectable, true);
        TabStop = true;
        BackColor = Tema.Fundo;
    }

    public int Selecionado
    {
        get { return selecionado; }
        set
        {
            int v = Math.Max(0, Math.Min(Opcoes.Length - 1, value));
            if (v == selecionado) return;
            selecionado = v;
            Invalidate();
            if (Mudou != null) Mudou(this, EventArgs.Empty);
        }
    }

    public int Tecla { get { return int.Parse(Opcoes[selecionado].Tecla); } }

    public bool Travada
    {
        get { return travada; }
        set { travada = value; TabStop = !value; Invalidate(); }
    }

    public string Nota { set { nota = value; Invalidate(); } }

    public void Mover(int d)
    {
        if (travada) return;
        Selecionado = (selecionado + d + Opcoes.Length) % Opcoes.Length;
    }

    protected override void OnGotFocus(EventArgs e) { base.OnGotFocus(e); Invalidate(); }
    protected override void OnLostFocus(EventArgs e) { base.OnLostFocus(e); Invalidate(); }

    protected override void OnMouseDown(MouseEventArgs e)
    {
        base.OnMouseDown(e);
        if (travada) return;
        Focus();
        int y = e.Y - tema.S(AlturaCabecalho);
        if (y >= 0 && y / tema.S(AlturaItem) < Opcoes.Length) Selecionado = y / tema.S(AlturaItem);
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        Graphics g = e.Graphics;
        g.SmoothingMode = SmoothingMode.AntiAlias;
        g.Clear(Tema.Fundo);
        bool foco = Focused;
        var caixa = new Rectangle(0, 0, Width - 1, Height - 1);
        using (GraphicsPath p = Tema.Arredondado(caixa, tema.S(10)))
        {
            using (var b = new SolidBrush(Tema.Painel)) g.FillPath(b, p);
            if (foco) using (var pen = new Pen(Tema.Destaque, tema.S(2))) g.DrawPath(pen, p);
        }

        const TextFormatFlags linha = TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine | TextFormatFlags.EndEllipsis | TextFormatFlags.VerticalCenter;
        int m = tema.S(16);
        TextRenderer.DrawText(g, passo, tema.Passo, new Rectangle(m, tema.S(8), Width - 2 * m, tema.S(22)),
            travada ? Tema.TextoApagado : Tema.Destaque, linha);
        TextRenderer.DrawText(g, titulo, tema.Cabecalho, new Rectangle(m, tema.S(30), Width - 2 * m, tema.S(28)),
            travada ? Tema.TextoFraco : Tema.Texto, linha);

        if (travada)
        {
            var r = new Rectangle(m, tema.S(AlturaCabecalho + 8), Width - 2 * m, tema.S(AlturaItem * 3));
            TextRenderer.DrawText(g, nota, tema.Normal, r, Tema.TextoFraco, TextFormatFlags.NoPrefix | TextFormatFlags.WordBreak);
            return;
        }

        for (int i = 0; i < Opcoes.Length; i++)
        {
            var r = new Rectangle(tema.S(8), tema.S(AlturaCabecalho + i * AlturaItem), Width - tema.S(16), tema.S(AlturaItem - 4));
            bool sel = i == selecionado;
            Color fundo = sel ? (foco ? Tema.Destaque : Tema.DestaqueFraco) : Tema.Item;
            using (GraphicsPath p = Tema.Arredondado(r, tema.S(7)))
            using (var b = new SolidBrush(fundo))
                g.FillPath(b, p);
            if (sel && !foco)
                using (var b = new SolidBrush(Tema.Destaque))
                    g.FillRectangle(b, r.X, r.Y + tema.S(8), tema.S(4), r.Height - tema.S(16));

            int tx = r.X + tema.S(14);
            Color cor = Tema.Texto;
            Color corDetalhe = sel ? Color.FromArgb(255, 226, 236) : Tema.TextoFraco;
            TextRenderer.DrawText(g, "[" + Opcoes[i].Tecla + "]  " + Opcoes[i].Titulo, tema.ItemTitulo,
                new Rectangle(tx, r.Y + tema.S(4), r.Right - tx - tema.S(8), tema.S(25)), cor, linha);
            TextRenderer.DrawText(g, Opcoes[i].Detalhe, tema.ItemDetalhe,
                new Rectangle(tx + tema.S(30), r.Y + tema.S(28), r.Right - tx - tema.S(38), tema.S(21)), corDetalhe, linha);
        }
    }
}

// Controle XInput (xinput1_4.dll, vem com o Windows 8+). Devolve os botoes recem-apertados; direcoes repetem se seguradas.
sealed class ControleXInput
{
    public const int Cima = 0x1, Baixo = 0x2, Esquerda = 0x4, Direita = 0x8, Start = 0x10, Back = 0x20, A = 0x1000, B = 0x2000;
    const int Direcoes = Cima | Baixo | Esquerda | Direita;
    const int ZonaMorta = 16000;

    [StructLayout(LayoutKind.Sequential)]
    struct Estado
    {
        public uint Pacote;
        public ushort Botoes;
        public byte GatilhoE, GatilhoD;
        public short LX, LY, RX, RY;
    }

    [DllImport("xinput1_4.dll")]
    static extern int XInputGetState(int indice, out Estado estado);

    bool disponivel = true, primeira = true;
    readonly bool[] conectado = new bool[4];
    int ultimaBusca = int.MinValue / 2, anterior, repetirEm;

    public bool Disponivel { get { return disponivel; } }

    public int Ler()
    {
        int agora = Environment.TickCount;
        int atual = 0;
        if (disponivel)
        {
            bool buscar = agora - ultimaBusca >= 1500;
            if (buscar) ultimaBusca = agora;
            for (int i = 0; i < 4; i++)
            {
                if (!conectado[i] && !buscar) continue;
                Estado s;
                int r;
                try { r = XInputGetState(i, out s); }
                catch (Exception) { disponivel = false; return 0; }
                conectado[i] = r == 0;
                if (r == 0) atual |= Botoes(s);
            }
        }

        if (primeira) { primeira = false; anterior = atual; return 0; }
        int novos = atual & ~anterior;
        int dir = atual & Direcoes;
        if ((novos & Direcoes) != 0) repetirEm = agora + 420;
        else if (dir != 0 && dir == (anterior & Direcoes) && agora - repetirEm >= 0)
        {
            novos |= dir;
            repetirEm = agora + 140;
        }
        anterior = atual;
        return novos;
    }

    static int Botoes(Estado s)
    {
        int b = s.Botoes & (Direcoes | Start | Back | A | B);
        int ax = Math.Abs((int)s.LX), ay = Math.Abs((int)s.LY);
        if (ay >= ax && ay > ZonaMorta) b |= s.LY > 0 ? Cima : Baixo;
        else if (ax > ZonaMorta) b |= s.LX > 0 ? Direita : Esquerda;
        return b;
    }
}

sealed class SeletorForm : Form
{
    const int Largura = 1312, Altura = 832;

    [DllImport("dwmapi.dll")]
    static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int value, int size);

    readonly Tema tema;
    readonly Coluna[] colunas;
    readonly Label resumo;
    readonly ControleXInput controle = new ControleXInput();
    readonly Timer timer = new Timer();
    int foco;

    public Escolha Resultado { get; private set; }

    public SeletorForm(Escolha inicial)
    {
        float escala;
        using (Graphics g = CreateGraphics()) escala = g.DpiX / 96f;
        Rectangle area = Screen.PrimaryScreen.WorkingArea;
        escala = Math.Min(escala, Math.Min(area.Width * 0.97f / Largura, (area.Height - 40) * 0.97f / Altura));
        tema = new Tema(escala);

        Text = "Larp-Navi";
        AutoScaleMode = AutoScaleMode.None;
        FormBorderStyle = FormBorderStyle.FixedSingle;
        MaximizeBox = false;
        StartPosition = FormStartPosition.Manual;
        BackColor = Tema.Fundo;
        ForeColor = Tema.Texto;
        Font = tema.Normal;
        ClientSize = new Size(tema.S(Largura), tema.S(Altura));
        try
        {
            using (Stream s = Assembly.GetExecutingAssembly().GetManifestResourceStream("larp-navi.ico"))
                if (s != null) Icon = new Icon(s);
        }
        catch { }

        int m = 28;
        Controls.Add(Rotulo("GTA VI - Larp RDNA1 v16", tema.Titulo, Tema.Texto, m, 16, 900, 38));
        Controls.Add(Rotulo("VRAM Recovery + MeshEmu Turbo + Native FP16   \u00b7   escolha as configura\u00e7\u00f5es e aperte Jogar",
            tema.Subtitulo, Tema.TextoFraco, m, 56, 1100, 24));

        colunas = new[]
        {
            new Coluna(tema, "PASSO 1/4", "PRESET GR\u00c1FICO / CONSOLE", new[]
            {
                new Opcao("1", "RDNA1 Otimizado", "Xbox Series S + settings.ini otimizado"),
                new Opcao("2", "Xbox Series S NATIVO", "Preset original Series S, SEM cortes"),
                new Opcao("3", "Xbox Series X NATIVO", "Preset original Series X, SEM cortes"),
            }, inicial.Preset - 1),
            new Coluna(tema, "PASSO 2/4", "UPSCALER / QUALIDADE", new[]
            {
                new Opcao("1", "XeSS Ultra Performance", "33%  -  640x368 interno - M\u00e1ximo FPS"),
                new Opcao("2", "XeSS Performance", "50%  -  960x544 interno - Equil\u00edbrio"),
                new Opcao("3", "XeSS Balanceado", "58%  -  1120x624 interno"),
                new Opcao("4", "XeSS Qualidade", "67%  -  1280x720 interno"),
                new Opcao("5", "XeSS Ultra Qualidade", "77%  -  1472x832 interno"),
                new Opcao("6", "XeSS Nativo (Native AA)", "100%  -  1920x1080 interno - Com Sanitizer HDR"),
                new Opcao("7", "Upscaler Nativo Console", "TAAU original - sem XeSS / sem FG"),
                new Opcao("8", "AMD FSR 3.1 Native AA", "100%  -  1920x1080 - ~2.5ms mais r\u00e1pido + FG!"),
            }, inicial.Upscaler - 1),
            new Coluna(tema, "PASSO 3/4", "FRAME GENERATION", new[]
            {
                new Opcao("0", "Desligado", "FPS nativo, menor lat\u00eancia"),
                new Opcao("1", "Intel XeSS-FG 2x + XeLL", "mais est\u00e1vel / melhor qualidade"),
                new Opcao("2", "Intel XeSS-FG 3x + XeLL", "pede 3x; SDK Intel pode limitar a 2x em AMD"),
                new Opcao("3", "Intel XeSS-FG 4x + XeLL", "pede 4x; SDK Intel pode limitar a 2x em AMD"),
                new Opcao("4", "MVFG 3x", "Multi-Frame 3x REAL na RX 5500 XT"),
                new Opcao("5", "MVFG 4x", "Multi-Frame 4x REAL na RX 5500 XT"),
                new Opcao("6", "MVFG 6x", "Multi-Frame 6x REAL na RX 5500 XT"),
                new Opcao("7", "AMD FSR 3.1 FG 2x", "Frame Gen nativo AMD - mais leve na RDNA1"),
            }, inicial.Fg),
            new Coluna(tema, "PASSO 4/4", "MOUSE E TECLADO", new[]
            {
                new Opcao("1", "Ligado", "Padr\u00e3o: mouse e teclado tamb\u00e9m jogam"),
                new Opcao("0", "Desligado", "S\u00f3 controle; cursor sempre escondido"),
            }, inicial.SemMouse ? 1 : 0),
        };
        colunas[2].Nota = "Nota: TAAU nativo do console n\u00e3o usa Frame Generation.\nFG definido como Desligado.";

        int[] larguras = { 364, 430, 430 };
        int x = m, topo = 98, alturaColuna = Coluna.AlturaCabecalho + 8 * Coluna.AlturaItem + 8;
        for (int i = 0; i < 3; i++)
        {
            Coluna c = colunas[i];
            c.Bounds = new Rectangle(tema.S(x), tema.S(topo), tema.S(larguras[i]), tema.S(alturaColuna));
            c.TabIndex = i;
            int indice = i;
            c.GotFocus += delegate { foco = indice; };
            c.Mudou += delegate { Atualizar(); };
            Controls.Add(c);
            x += larguras[i] + 16;
        }
        colunas[0].Height = tema.S(Coluna.AlturaCabecalho + 3 * Coluna.AlturaItem + 8);

        int yMouse = topo + Coluna.AlturaCabecalho + 3 * Coluna.AlturaItem + 8 + 16;
        int alturaMouse = Coluna.AlturaCabecalho + 2 * Coluna.AlturaItem + 8;
        colunas[3].Bounds = new Rectangle(tema.S(m), tema.S(yMouse), tema.S(larguras[0]), tema.S(alturaMouse));
        colunas[3].TabIndex = 3;
        colunas[3].GotFocus += delegate { foco = 3; };
        colunas[3].Mudou += delegate { Atualizar(); };
        Controls.Add(colunas[3]);

        int yResumo = yMouse + alturaMouse + 22;
        Controls.Add(Rotulo("VAI INICIAR COM", tema.Passo, Tema.Destaque, m + 6, yResumo, 360, 22));
        resumo = Rotulo("", tema.Normal, Tema.Texto, m + 6, yResumo + 26, 362, 130);
        Controls.Add(resumo);

        int yRodape = Math.Max(topo + alturaColuna, yResumo + 26 + 130) + 22;
        Controls.Add(Rotulo("\u2191\u2193 escolher     \u2190\u2192 / Tab trocar de passo     Enter ou A: Jogar     B / Backspace: voltar     Esc: sair",
            tema.Normal, Tema.TextoFraco, m, yRodape + 14, 900, 26));
        var sair = Botao("Sair", Tema.Item, Largura - m - 130, yRodape, 130);
        sair.Click += delegate { Sair(); };
        var jogar = Botao("Jogar", Tema.Destaque, Largura - m - 130 - 14 - 200, yRodape, 200);
        jogar.Click += delegate { Jogar(); };
        Controls.Add(jogar);
        Controls.Add(sair);

        Atualizar();
        timer.Interval = 40;
        timer.Tick += delegate { LerControle(); };
    }

    Label Rotulo(string texto, Font fonte, Color cor, int x, int y, int w, int h)
    {
        var l = new Label();
        l.Text = texto; l.Font = fonte; l.ForeColor = cor; l.BackColor = Tema.Fundo;
        l.AutoSize = false; l.UseMnemonic = false;
        l.Bounds = new Rectangle(tema.S(x), tema.S(y), tema.S(w), tema.S(h));
        return l;
    }

    Button Botao(string texto, Color cor, int x, int y, int w)
    {
        var b = new Button();
        b.Text = texto; b.Font = tema.Botao; b.ForeColor = Tema.Texto; b.BackColor = cor;
        b.FlatStyle = FlatStyle.Flat; b.FlatAppearance.BorderSize = 0; b.UseMnemonic = false;
        b.TabStop = false; b.Cursor = Cursors.Hand;
        b.Bounds = new Rectangle(tema.S(x), tema.S(y), tema.S(w), tema.S(54));
        return b;
    }

    Escolha Atual()
    {
        return new Escolha(colunas[0].Tecla, colunas[1].Tecla, colunas[2].Tecla, colunas[3].Tecla == 0);
    }

    void Atualizar()
    {
        Escolha e = Atual();
        colunas[2].Travada = !e.TemFg;
        resumo.Text = "Preset:  " + e.PresetLabel + "\nUpscaler:  " + e.XessLabel + "\nFrameGen:  " + e.FgLabel +
            "\nMouse e teclado:  " + (e.SemMouse ? "Desligado" : "Ligado") +
            "\n\nAbre sempre com a \u00faltima escolha usada.";
    }

    protected override void OnLoad(EventArgs e)
    {
        base.OnLoad(e);
        Rectangle area = Screen.PrimaryScreen.WorkingArea;
        Location = new Point(area.X + Math.Max(0, (area.Width - Width) / 2), area.Y + Math.Max(0, (area.Height - Height) / 2));
    }

    protected override void OnHandleCreated(EventArgs e)
    {
        base.OnHandleCreated(e);
        try { int sim = 1; DwmSetWindowAttribute(Handle, 20, ref sim, 4); } catch { }
    }

    protected override void OnShown(EventArgs e)
    {
        base.OnShown(e);
        TopMost = true;
        Activate();
        TopMost = false;
        colunas[0].Focus();
        timer.Start();
    }

    protected override void OnFormClosed(FormClosedEventArgs e)
    {
        timer.Stop();
        base.OnFormClosed(e);
    }

    protected override bool ProcessCmdKey(ref Message msg, Keys keyData)
    {
        switch (keyData)
        {
            case Keys.Enter: Jogar(); return true;
            case Keys.Escape: Sair(); return true;
            case Keys.Back: Voltar(); return true;
            case Keys.Up: colunas[foco].Mover(-1); FocarColuna(foco); return true;
            case Keys.Down: colunas[foco].Mover(1); FocarColuna(foco); return true;
            case Keys.Left: Passo(-1); return true;
            case Keys.Right: Passo(1); return true;
        }
        return base.ProcessCmdKey(ref msg, keyData);
    }

    void FocarColuna(int i)
    {
        foco = i;
        if (!colunas[i].Focused) colunas[i].Focus();
    }

    void Passo(int d)
    {
        for (int i = foco + d; i >= 0 && i < colunas.Length; i += d)
        {
            if (colunas[i].Travada) continue;
            FocarColuna(i);
            return;
        }
        FocarColuna(foco);
    }

    void Voltar()
    {
        if (foco > 0) Passo(-1);
        else Sair();
    }

    void Jogar()
    {
        Resultado = Atual();
        Close();
    }

    void Sair()
    {
        Resultado = null;
        Close();
    }

    void LerControle()
    {
        int b = controle.Ler();
        if (b == 0) return;
        if (Form.ActiveForm != this) Activate();
        if ((b & (ControleXInput.A | ControleXInput.Start)) != 0) { Jogar(); return; }
        if ((b & ControleXInput.Back) != 0) { Sair(); return; }
        if ((b & ControleXInput.B) != 0) { Voltar(); return; }
        if ((b & ControleXInput.Cima) != 0) { colunas[foco].Mover(-1); FocarColuna(foco); }
        if ((b & ControleXInput.Baixo) != 0) { colunas[foco].Mover(1); FocarColuna(foco); }
        if ((b & ControleXInput.Esquerda) != 0) Passo(-1);
        if ((b & ControleXInput.Direita) != 0) Passo(1);
    }
}
