// LarpNaviCore.cs - codigo comum do Larp-Navi.exe (um clique, 2 / 8 / 1) e do Larp-Navi Seletor.exe (escolhe a cada vez).
// Reproduz o "Jogar - RDNA1 v8 XeSS (Escolher Qualidade).cmd": os valores que ele deriva de cada tecla, o user.env que
// ele escreve, a troca do data\7952987A\settings.ini (com o backup em settings.rdna1.ini) e o launch.ps1 que ele roda.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Windows.Forms;

// Uma combinacao do .cmd pelas teclas de cada passo: preset 1-3, upscaler 1-8, frame gen 0-7.
// Com upscaler 7 (TAAU nativo) o .cmd pula o passo 3 e o FG fica desligado; Fg e guardado mesmo assim (ultima escolha).
// SemMouse (opcao extra, nao existe no .cmd): desliga mouse e teclado no jogo (LARP_KBM=0, so controle).
sealed class Escolha
{
    public readonly int Preset, Upscaler, Fg;
    public readonly bool SemMouse;
    public readonly string PresetMode, PresetLabel, ConsoleArg;
    public readonly string UpscalerEngine, XessMode, XessLabel;
    public readonly string FgGen = "off", FgMult = "off", XessFgNum = "", FgLabel = "Desligado - FPS nativo";

    public Escolha(int preset, int upscaler, int fg, bool semMouse = false)
    {
        SemMouse = semMouse;
        if (preset < 1 || preset > 3) throw new ArgumentException("preset vai de 1 a 3, nao " + preset);
        if (upscaler < 1 || upscaler > 8) throw new ArgumentException("upscaler vai de 1 a 8, nao " + upscaler);
        if (fg < 0 || fg > 7) throw new ArgumentException("frame gen vai de 0 a 7, nao " + fg);
        Preset = preset; Upscaler = upscaler; Fg = fg;

        switch (preset)
        {
            case 1: PresetMode = "rdna1"; PresetLabel = "RDNA1 Otimizado - Series S"; ConsoleArg = "-SeriesS"; break;
            case 2: PresetMode = "stock_s"; PresetLabel = "Xbox Series S NATIVO - Sem cortes"; ConsoleArg = "-SeriesS"; break;
            default: PresetMode = "stock_x"; PresetLabel = "Xbox Series X NATIVO - Sem cortes"; ConsoleArg = ""; break;
        }

        UpscalerEngine = "xess";
        switch (upscaler)
        {
            case 1: XessMode = "ultra performance"; XessLabel = "XeSS Ultra Performance - 33%"; break;
            case 2: XessMode = "performance"; XessLabel = "XeSS Performance - 50%"; break;
            case 3: XessMode = "balanced"; XessLabel = "XeSS Balanceado - 58%"; break;
            case 4: XessMode = "quality"; XessLabel = "XeSS Qualidade - 67%"; break;
            case 5: XessMode = "ultra quality"; XessLabel = "XeSS Ultra Qualidade - 77%"; break;
            case 6: XessMode = "native"; XessLabel = "XeSS Native AA - 100%"; break;
            case 7: UpscalerEngine = "off"; XessMode = "default"; XessLabel = "TAAU Nativo do Console - sem FG"; break;
            default: UpscalerEngine = "fsr"; XessMode = "native"; XessLabel = "AMD FSR 3.1 Native AA - 100%"; break;
        }

        if (!TemFg) return;
        switch (fg)
        {
            case 1: FgGen = "xess"; FgMult = "2x"; XessFgNum = "2"; FgLabel = "Intel XeSS-FG 2x + XeLL"; break;
            case 2: FgGen = "xess"; FgMult = "3x"; XessFgNum = "3"; FgLabel = "Intel XeSS-FG 3x + XeLL"; break;
            case 3: FgGen = "xess"; FgMult = "4x"; XessFgNum = "4"; FgLabel = "Intel XeSS-FG 4x + XeLL"; break;
            case 4: FgGen = "mvfg"; FgMult = "3x"; FgLabel = "MVFG 3x real"; break;
            case 5: FgGen = "mvfg"; FgMult = "4x"; FgLabel = "MVFG 4x real"; break;
            case 6: FgGen = "mvfg"; FgMult = "6x"; FgLabel = "MVFG 6x real"; break;
            case 7: FgGen = "fsr"; FgMult = "2x"; FgLabel = "AMD FSR 3.1 FG 2x"; break;
        }
    }

    public bool TemFg { get { return Upscaler != 7; } }

    public string Codigo { get { return Preset + " / " + Upscaler + (TemFg ? " / " + Fg : ""); } }

    public string Resumo { get { return "Preset: " + PresetLabel + " | Upscaler: " + XessLabel + " | FG: " + FgLabel; } }

    // "2/8/1", "2,8,1", "2 8 1" ou "281"; com upscaler 7 o FG pode faltar ("1/7").
    public static Escolha Parse(string s)
    {
        string[] p = s.Trim().Split(new[] { '/', ',', ' ' }, StringSplitOptions.RemoveEmptyEntries);
        if (p.Length == 1 && p[0].Length > 1)
        {
            p = new string[p[0].Length];
            for (int i = 0; i < p.Length; i++) p[i] = s.Trim()[i].ToString();
        }
        if (p.Length < 2 || p.Length > 3) throw new ArgumentException("escolhas invalidas: " + s);
        int u = int.Parse(p[1]);
        if (p.Length == 2 && u != 7) throw new ArgumentException("falta o frame gen (0-7): " + s);
        return new Escolha(int.Parse(p[0]), u, p.Length == 3 ? int.Parse(p[2]) : 0);
    }
}

static class LarpCore
{
    public const string StockIniLine = "; Preset NATIVO do console - todas as opcoes graficas no padrao original";

    static readonly string[] Comuns =
    {
        "LARP_PIPELINE_NO_HOLD=1",
        "LARP_PIPELINE_WAIT_MS=4",
        "LARP_PRELOAD_THREADS=6",
        "LARP_LASTING_LIVE_WAIT_MS=16",
        "LARP_CULL_FIRST=1",
        "LARP_MESH_FAST=1",
        "LARP_MESH_FAST_AMD=1",
        "LARP_MESH_EMU_SYNC=precise",
        "LARP_MESH_EMU_MB=6",
        "LARP_MESH_COMPACT_MB=4",
        "LARP_MESH_EMU_RING=32",
        "LARP_MESH_ROOT_DELTA=1",
        "LARP_OPT_SKIP_UNTOUCHED_LISTS=0",
        "LARP_EMPTY_WALKS=1",
        "LARP_SKIP_NORT_PROBES=0",
        "LARP_SKIP_PIPELINES=",
        "LARP_AMBIENT_HYBRID=0",
        "LARP_AMBIENT_SHADE=0",
        "LARP_AMBIENT_CHROMA_SCRUB=1",
        "LARP_PAGER_BACKOFF=1",
        "LARP_SUBRENDER_WORKERS=5",
        "LARP_ASYNC_COMPUTE=1",
        "LARP_BARRIER_MERGE=1",
        "LARP_SHADOW_SLABS=1",
        "LARP_COMPACT_TEXTURES=1",
        "LARP_SHED_DXIL=1",
        "LARP_STREAM_NATIVE_POOL=1",
        "LARP_RDNA_FLOAT=1",
        "LARP_F16_HW_CVT=1",
        "LARP_NATIVE_F16=1",
        "LARP_COHERENT_VIEWS=smart",
        "LARP_XESS_SANITIZE=1",
        "LARP_CARD_TIMES=0",
    };

    static readonly string[] SoRdna1 =
    {
        "LARP_SKIP_SHADOW_MESH=keep=3",
        "LARP_SKIP_SHADOW_VS=keep=3",
        "LARP_DYN_LOD=22,28,0.50,0.75",
        "LARP_MIP_BIAS=auto-soft",
        "LARP_CROWD_DENSITY=0.15",
        "LARP_TRAFFIC_DENSITY=0.20",
    };

    [DllImport("user32.dll")]
    static extern bool AllowSetForegroundWindow(int processId);

    public static string PastaDoExe()
    {
        return Path.GetDirectoryName(Path.GetFullPath(Assembly.GetEntryAssembly().Location));
    }

    public const string ExeDoJogo = "game_scarlett_master.exe";

    // Primeira vez (ou pasta do jogo movida): sem um game-dir.txt que aponte para o jogo, pede a pasta do jogo
    // no seletor de pastas do Windows e grava o game-dir.txt como o configure.cmd (bin\configure.ps1) grava.
    // Com o game-dir.txt valido nao mostra nada. false = o usuario cancelou.
    public static bool GarantirPastaDoJogo(string root)
    {
        string arquivo = Path.Combine(root, "game-dir.txt");
        string atual = LerPastaDoJogo(arquivo);
        if (atual != null && TemJogo(root, atual)) return true;

        Application.EnableVisualStyles();
        if (atual != null)
            MessageBox.Show("A pasta do jogo salva em game-dir.txt n\u00e3o tem o " + ExeDoJogo + ":\n\n" + atual +
                "\n\nEscolha a pasta do jogo de novo.", "Larp-Navi", MessageBoxButtons.OK, MessageBoxIcon.Warning);
        string inicial = Directory.GetParent(root) != null ? Directory.GetParent(root).FullName : root;
        while (true)
        {
            string pasta = SeletorDePasta.Escolher("Larp-Navi: escolha a pasta do jogo (a que tem o " + ExeDoJogo + ")", inicial);
            if (pasta == null) return false;
            if (TemJogo(root, pasta))
            {
                File.WriteAllText(arquivo, Path.GetFullPath(pasta) + "\r\n", new UTF8Encoding(true));
                return true;
            }
            MessageBox.Show("N\u00e3o achei o " + ExeDoJogo + " em:\n\n" + pasta +
                "\n\nEscolha a pasta do jogo que tem esse arquivo.", "Larp-Navi", MessageBoxButtons.OK, MessageBoxIcon.Warning);
            inicial = pasta;
        }
    }

    // A 1a linha sem espacos, como o launch.ps1 le (Get-Content -TotalCount 1).Trim(); null se nao houver.
    static string LerPastaDoJogo(string arquivo)
    {
        try
        {
            if (!File.Exists(arquivo)) return null;
            using (var r = new StreamReader(arquivo, Encoding.Default, true))
            {
                string linha = r.ReadLine();
                linha = linha == null ? "" : linha.Trim();
                return linha.Length > 0 ? linha : null;
            }
        }
        catch { return null; }
    }

    // Pasta relativa: a partir da pasta do pacote, onde o launch.ps1 roda.
    static bool TemJogo(string root, string pasta)
    {
        try { return File.Exists(Path.Combine(Path.Combine(root, pasta), ExeDoJogo)); }
        catch { return false; }
    }

    // As linhas do :WRITE_ENV do .cmd, na mesma ordem; so a linha 1 (comentario) e de quem gerou.
    public static List<string> EnvLines(Escolha e, string cabecalho)
    {
        var l = new List<string>();
        l.Add(cabecalho);
        l.Add("# " + e.Resumo);
        l.AddRange(Comuns);
        if (e.PresetMode == "rdna1") l.AddRange(SoRdna1);
        l.Add("LARP_RESOLUTION=1920x1080");
        if (e.UpscalerEngine == "off")
            l.Add("LARP_UPSCALER=off");
        else
        {
            l.Add("LARP_UPSCALER=" + e.UpscalerEngine);
            l.Add("LARP_UPSCALER_SCALE=" + e.XessMode);
        }
        if (e.FgGen == "off")
        {
            l.Add("LARP_FRAME_GENERATION=off");
            l.Add("LARP_XESS_FG=");
        }
        else
        {
            l.Add("LARP_FRAME_GENERATOR=" + e.FgGen);
            l.Add("LARP_FRAME_GENERATION=" + e.FgMult);
            l.Add("LARP_XESS_FG=" + (e.FgGen == "xess" ? e.XessFgNum : ""));
        }
        l.Add("LARP_FRAME_RATE=");
        if (e.SemMouse) l.Add("LARP_KBM=0");
        return l;
    }

    // Argumento opcional (por exemplo nas opcoes de inicializacao da Steam): desliga mouse e teclado no jogo.
    public const string ArgSemMouse = "--sem-mouse";

    // Tira ArgSemMouse de args (ele nao vai para o launch.ps1); true se estava la.
    public static bool TirarSemMouse(ref string[] args)
    {
        var resto = new List<string>();
        bool achou = false;
        foreach (string a in args)
        {
            if (string.Equals(a, ArgSemMouse, StringComparison.OrdinalIgnoreCase)) achou = true;
            else resto.Add(a);
        }
        args = resto.ToArray();
        return achou;
    }

    // Mesmo conteudo e quebras de linha (CRLF) que o "echo >>" do .cmd escreve.
    public static void WriteEnv(string path, IList<string> lines)
    {
        var sb = new StringBuilder();
        foreach (string line in lines) sb.Append(line).Append("\r\n");
        File.WriteAllText(path, sb.ToString(), Encoding.ASCII);
    }

    // Igual ao trecho :AFTER_FG do .cmd. Saves nunca sao tocados.
    //   stock_s / stock_x: guarda o settings.ini em settings.rdna1.ini (so se o modo anterior nao era "stock"),
    //     troca o settings.ini pela linha do preset nativo e grava "stock" em settings.mode.
    //   rdna1: se o modo anterior era "stock", volta o settings.rdna1.ini para settings.ini; senao guarda o
    //     settings.ini atual em settings.rdna1.ini. Grava "rdna1" em settings.mode.
    public static void ApplySettings(string dataDir, string presetMode)
    {
        if (!Directory.Exists(dataDir)) return;
        string curIni = Path.Combine(dataDir, "settings.ini");
        string rdna1Ini = Path.Combine(dataDir, "settings.rdna1.ini");
        string modeFile = Path.Combine(dataDir, "settings.mode");

        string prevMode = "rdna1";
        if (File.Exists(modeFile))
        {
            using (var r = new StreamReader(modeFile, Encoding.Default))
            {
                string first = r.ReadLine();
                if (!string.IsNullOrEmpty(first)) prevMode = first;
            }
        }
        bool prevStock = string.Equals(prevMode, "stock", StringComparison.OrdinalIgnoreCase);

        if (presetMode == "rdna1")
        {
            if (prevStock)
            {
                if (File.Exists(rdna1Ini)) File.Copy(rdna1Ini, curIni, true);
            }
            else if (File.Exists(curIni)) File.Copy(curIni, rdna1Ini, true);
            File.WriteAllText(modeFile, "rdna1\r\n", Encoding.ASCII);
            return;
        }

        if (!prevStock && File.Exists(curIni)) File.Copy(curIni, rdna1Ini, true);
        File.WriteAllText(curIni, StockIniLine + "\r\n", Encoding.ASCII);
        File.WriteAllText(modeFile, "stock\r\n", Encoding.ASCII);
    }

    // Aplica a escolha (settings.ini + user.env) e roda bin\launch.ps1 sem janela de console, como o .cmd faz
    // ("launch.ps1 <arg do console> <args extras>"). Espera o jogo fechar e devolve o codigo de saida dele.
    // Grava logs\<logName>; so mostra uma janela se o launch.ps1 falhar com erro.
    public static int Jogar(string root, string exeName, string logName, string envHeader, Escolha e, string[] args)
    {
        string logDir = Path.Combine(root, "logs");
        string logPath = Path.Combine(logDir, logName);
        var log = new StringBuilder();
        Action<string> note = delegate(string s) { lock (log) log.AppendLine(DateTime.Now.ToString("yyyy-MM-dd HH:mm:ss") + "  " + s); };

        int exitCode;
        var errText = new StringBuilder();
        try
        {
            note(exeName + " em " + root);
            note(e.Resumo);
            if (e.SemMouse) note("Mouse e teclado: desligados (LARP_KBM=0)");
            ApplySettings(Path.Combine(root, "data", "7952987A"), e.PresetMode);
            WriteEnv(Path.Combine(root, "user.env"), EnvLines(e, envHeader));
            note("user.env e settings.ini escritos");

            string launchPs1 = Path.Combine(root, "bin", "launch.ps1");
            if (!File.Exists(launchPs1)) throw new FileNotFoundException("nao achei " + launchPs1);
            string ps = Path.Combine(Environment.SystemDirectory, @"WindowsPowerShell\v1.0\powershell.exe");
            if (!File.Exists(ps)) ps = "powershell.exe";

            var argLine = new StringBuilder("-NoProfile -ExecutionPolicy Bypass -File " + Quote(launchPs1));
            if (e.ConsoleArg.Length > 0) argLine.Append(' ').Append(e.ConsoleArg);
            foreach (string a in args) argLine.Append(' ').Append(Quote(a));

            var psi = new ProcessStartInfo(ps, argLine.ToString());
            psi.UseShellExecute = false;
            psi.CreateNoWindow = true;
            psi.WorkingDirectory = root;
            psi.RedirectStandardOutput = true;
            psi.RedirectStandardError = true;

            AllowSetForegroundWindow(-1);
            note("iniciando: " + ps + " " + argLine);
            using (Process p = Process.Start(psi))
            {
                p.OutputDataReceived += delegate(object s, DataReceivedEventArgs d) { if (d.Data != null) note("ps> " + d.Data); };
                p.ErrorDataReceived += delegate(object s, DataReceivedEventArgs d)
                {
                    if (d.Data == null) return;
                    note("ps! " + d.Data);
                    lock (errText) errText.AppendLine(d.Data);
                };
                p.BeginOutputReadLine();
                p.BeginErrorReadLine();
                while (!p.WaitForExit(int.MaxValue)) { }
                Thread.Sleep(500);
                exitCode = p.ExitCode;
            }
            note("launch.ps1 terminou, codigo " + exitCode);
        }
        catch (Exception ex)
        {
            exitCode = 1;
            note("ERRO: " + ex.Message);
            lock (errText) errText.AppendLine(ex.Message);
        }

        try
        {
            Directory.CreateDirectory(logDir);
            lock (log) File.WriteAllText(logPath, log.ToString(), new UTF8Encoding(false));
        }
        catch { }

        string err;
        lock (errText) err = errText.ToString().Trim();
        if (exitCode != 0 && err.Length > 0)
        {
            if (err.Length > 1500) err = err.Substring(0, 1500) + "...";
            MessageBox.Show("O jogo nao abriu (codigo " + exitCode + "):\n\n" + err + "\n\nDetalhes: " + logPath,
                "Larp-Navi", MessageBoxButtons.OK, MessageBoxIcon.Error);
        }
        return exitCode;
    }

    public static string Quote(string a)
    {
        if (a.Length > 0 && a.IndexOfAny(new[] { ' ', '\t', '"' }) < 0) return a;
        return "\"" + a.Replace("\"", "\\\"") + "\"";
    }
}

// Seletor de pastas do Windows (IFileOpenDialog com FOS_PICKFOLDERS): aceita colar ou digitar o caminho.
static class SeletorDePasta
{
    [ComImport, Guid("DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7")]
    class FileOpenDialogCo { }

    [ComImport, Guid("42f85136-db7e-439c-85f1-e4075d135fc8"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IFileDialog
    {
        [PreserveSig] int Show(IntPtr parent);
        void SetFileTypes(uint count, IntPtr specs);
        void SetFileTypeIndex(uint index);
        void GetFileTypeIndex(out uint index);
        void Advise(IntPtr sink, out uint cookie);
        void Unadvise(uint cookie);
        void SetOptions(uint options);
        void GetOptions(out uint options);
        void SetDefaultFolder(IShellItem item);
        void SetFolder(IShellItem item);
        void GetFolder(out IShellItem item);
        void GetCurrentSelection(out IShellItem item);
        void SetFileName([MarshalAs(UnmanagedType.LPWStr)] string name);
        void GetFileName([MarshalAs(UnmanagedType.LPWStr)] out string name);
        void SetTitle([MarshalAs(UnmanagedType.LPWStr)] string title);
        void SetOkButtonLabel([MarshalAs(UnmanagedType.LPWStr)] string text);
        void SetFileNameLabel([MarshalAs(UnmanagedType.LPWStr)] string label);
        void GetResult(out IShellItem item);
    }

    [ComImport, Guid("43826D1E-E718-42EE-BC55-A1E261C37BFE"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IShellItem
    {
        void BindToHandler(IntPtr pbc, ref Guid bhid, ref Guid riid, out IntPtr ppv);
        void GetParent(out IShellItem parent);
        void GetDisplayName(uint sigdn, [MarshalAs(UnmanagedType.LPWStr)] out string name);
    }

    [DllImport("shell32.dll", CharSet = CharSet.Unicode, PreserveSig = false)]
    static extern void SHCreateItemFromParsingName(string path, IntPtr pbc, ref Guid riid, out IShellItem item);

    const uint FosNoChangeDir = 0x8, FosPickFolders = 0x20, FosForceFileSystem = 0x40, FosPathMustExist = 0x800;
    const uint SigdnFileSysPath = 0x80058000;

    // Caminho escolhido, ou null se cancelou.
    public static string Escolher(string titulo, string inicial)
    {
        var dlg = (IFileDialog)new FileOpenDialogCo();
        try
        {
            dlg.SetOptions(FosPickFolders | FosForceFileSystem | FosPathMustExist | FosNoChangeDir);
            dlg.SetTitle(titulo);
            dlg.SetOkButtonLabel("Usar esta pasta");
            if (Directory.Exists(inicial))
            {
                try
                {
                    Guid iid = typeof(IShellItem).GUID;
                    IShellItem pasta;
                    SHCreateItemFromParsingName(inicial, IntPtr.Zero, ref iid, out pasta);
                    dlg.SetFolder(pasta);
                }
                catch { }
            }
            if (dlg.Show(IntPtr.Zero) != 0) return null;
            IShellItem item;
            dlg.GetResult(out item);
            string caminho;
            item.GetDisplayName(SigdnFileSysPath, out caminho);
            return caminho;
        }
        finally { Marshal.ReleaseComObject(dlg); }
    }
}
