using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Windows.Forms;
using Microsoft.Win32;

[assembly: AssemblyTitle("True Mouse Scroll")]
[assembly: AssemblyDescription("Real-time mouse-wheel glitch correction for worn scroll encoders")]
[assembly: AssemblyCompany("Rewdzi")]
[assembly: AssemblyProduct("True Mouse Scroll")]
[assembly: AssemblyCopyright("Copyright © 2026 Rewdzi")]
[assembly: AssemblyVersion("1.0.1.0")]
[assembly: AssemblyFileVersion("1.0.1.0")]

internal static class TrueMouseScroll
{
    private const int WhMouseLl = 14;
    private const int WmMouseWheel = 0x020A;
    private const uint WmQuit = 0x0012;
    private const uint WmAppRehook = 0x8001;
    private const uint LlmhfInjected = 0x00000001;
    private const uint InputMouse = 0;
    private const uint MouseEventfWheel = 0x0800;
    private const int DefaultLockMilliseconds = 1200;
    private const int MinimumAdaptiveMilliseconds = 60;
    private const int MaximumAdaptiveMilliseconds = 300;
    private const int SustainedReversalGapMilliseconds = 180;
    private const int SustainedReversalTicks = 3;
    private const int HoldConfirmMilliseconds = 65;
    private const int PostPauseGuardMilliseconds = 95;
    private const int HistoryCapacity = 100;
    private const int BounceSampleCapacity = 32;

    private static readonly IntPtr InjectedSignature = new IntPtr(0x544D5301);
    private static readonly LowLevelMouseProc HookCallback = MouseHookCallback;
    private static readonly object StateLock = new object();
    private static readonly Stopwatch RunningTime = Stopwatch.StartNew();
    private static readonly WheelEvent[] History = new WheelEvent[HistoryCapacity];
    private static readonly int[] BounceSamples = new int[BounceSampleCapacity];
    private static readonly List<WheelEvent> PendingOpposite = new List<WheelEvent>(4);
    private static readonly Queue<int> PendingInjections = new Queue<int>(16);
    private static readonly AutoResetEvent InjectionWakeEvent = new AutoResetEvent(false);
    private static readonly ManualResetEvent HookReadyEvent = new ManualResetEvent(false);

    private static IntPtr hookHandle = IntPtr.Zero;
    private static Thread hookThread;
    private static Thread injectionThread;
    private static uint hookThreadId;
    private static volatile bool shuttingDown;
    private static long lastHookActivityAt;
    private static long totalHookRecoveries;
    private static Point lastWatchedCursor;
    private static bool hasWatchedCursor;
    private static NotifyIcon trayIcon;
    private static DiagnosticsForm diagnosticsForm;
    private static System.Windows.Forms.Timer statusTimer;
    private static volatile bool enabled = true;
    private static bool adaptiveMode = false;
    private static bool forwardConvertMode = true;
    private static int manualLockMilliseconds = DefaultLockMilliseconds;
    private static int adaptiveLockMilliseconds = 250;
    private static int lastAcceptedDirection;
    private static long lastAcceptedAt;
    private static long lastRawAt;
    private static int pendingOppositeDirection;
    private static long pendingOppositeAt;
    private static bool pendingAfterPause;
    private static int historyNext;
    private static int historyCount;
    private static int bounceSampleNext;
    private static int bounceSampleCount;
    private static long eventSequence;
    private static long totalEvents;
    private static long totalBlocked;
    private static long totalConverted;
    private static long totalConfirmedBounces;
    private static long totalSustainedReversals;

    [STAThread]
    private static void Main(string[] args)
    {
        if (args.Length > 0 && String.Equals(args[0], "--startup", StringComparison.OrdinalIgnoreCase))
            Thread.Sleep(5000);

        bool ownsMutex;
        using (var mutex = new Mutex(true, "TrueMouseScroll-9C4E1B2A", out ownsMutex))
        {
            if (!ownsMutex)
                return;

            manualLockMilliseconds = ReadManualLockMilliseconds();
            adaptiveMode = ReadAdaptiveMode();
            forwardConvertMode = ReadForwardConvertMode();
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);

            if (!StartWorkerThreads())
            {
                MessageBox.Show("True Mouse Scroll could not start its mouse hook.", "True Mouse Scroll",
                    MessageBoxButtons.OK, MessageBoxIcon.Error);
                return;
            }

            SystemEvents.SessionSwitch += OnSessionSwitch;
            SystemEvents.PowerModeChanged += OnPowerModeChanged;
            CreateTrayIcon();
            Application.ApplicationExit += delegate { CleanUp(); };
            Application.Run();
        }
    }

    private static void CreateTrayIcon()
    {
        var menu = new ContextMenuStrip();
        var enabledItem = new ToolStripMenuItem("Enabled (uncheck for games)") { Checked = true, CheckOnClick = true };
        enabledItem.CheckedChanged += delegate
        {
            enabled = enabledItem.Checked;
            ResetDirectionState();
            UpdateTooltip();
        };
        menu.Items.Add(enabledItem);

        var smoothItem = new ToolStripMenuItem("Auto-fix wrong ticks (keep scrolling)")
        {
            Checked = forwardConvertMode,
            CheckOnClick = true
        };
        smoothItem.CheckedChanged += delegate
        {
            forwardConvertMode = smoothItem.Checked;
            WriteForwardConvertMode(forwardConvertMode);
            ResetDirectionState();
            UpdateTooltip();
        };
        menu.Items.Add(smoothItem);

        var adaptiveItem = new ToolStripMenuItem("Auto-adjust wait time")
        {
            Checked = adaptiveMode,
            CheckOnClick = true
        };
        menu.Items.Add(adaptiveItem);

        var timingMenu = new ToolStripMenuItem("Wait time before reversing");
        foreach (int milliseconds in new[] { 500, 800, 1000, 1200, 1500 })
        {
            int selectedValue = milliseconds;
            string label = (milliseconds / 1000.0).ToString("0.0") + " sec" + (milliseconds == DefaultLockMilliseconds ? " (default)" : "");
            var item = new ToolStripMenuItem(label)
            {
                Checked = milliseconds == manualLockMilliseconds
            };
            item.Click += delegate
            {
                manualLockMilliseconds = selectedValue;
                adaptiveMode = false;
                adaptiveItem.Checked = false;
                foreach (ToolStripMenuItem sibling in timingMenu.DropDownItems)
                    sibling.Checked = ReferenceEquals(sibling, item);
                WriteManualLockMilliseconds(selectedValue);
                WriteAdaptiveMode(false);
                ResetDirectionState();
                UpdateTooltip();
            };
            timingMenu.DropDownItems.Add(item);
        }
        menu.Items.Add(timingMenu);

        adaptiveItem.CheckedChanged += delegate
        {
            adaptiveMode = adaptiveItem.Checked;
            WriteAdaptiveMode(adaptiveMode);
            ResetDirectionState();
            UpdateTooltip();
        };

        menu.Items.Add(new ToolStripSeparator());
        var diagnosticsItem = new ToolStripMenuItem("Show live scroll log");
        diagnosticsItem.Click += delegate { ShowDiagnostics(); };
        menu.Items.Add(diagnosticsItem);

        var resetItem = new ToolStripMenuItem("Reset scroll log");
        resetItem.Click += delegate { ResetDiagnostics(); };
        menu.Items.Add(resetItem);
        menu.Items.Add(new ToolStripSeparator());

        var exitItem = new ToolStripMenuItem("Exit");
        exitItem.Click += delegate { Application.Exit(); };
        menu.Items.Add(exitItem);

        trayIcon = new NotifyIcon
        {
            Icon = LoadApplicationIcon(),
            ContextMenuStrip = menu,
            Visible = true
        };
        trayIcon.MouseUp += delegate(object sender, MouseEventArgs args)
        {
            if (args.Button == MouseButtons.Left)
            {
                MethodInfo showMenu = typeof(NotifyIcon).GetMethod("ShowContextMenu", BindingFlags.Instance | BindingFlags.NonPublic);
                if (showMenu != null)
                    showMenu.Invoke(trayIcon, null);
                else
                    menu.Show(Cursor.Position);
            }
        };

        statusTimer = new System.Windows.Forms.Timer { Interval = 1000 };
        statusTimer.Tick += delegate
        {
            CheckHookHealth();
            UpdateTooltip();
        };
        statusTimer.Start();
        UpdateTooltip();
    }

    private static Icon LoadApplicationIcon()
    {
        try
        {
            Icon icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath);
            if (icon != null)
                return icon;
        }
        catch { }
        return SystemIcons.Application;
    }

    private static IntPtr MouseHookCallback(int code, IntPtr message, IntPtr data)
    {
        if (code >= 0)
        {
            long now = RunningTime.ElapsedMilliseconds;
            Interlocked.Exchange(ref lastHookActivityAt, now);
            if (message.ToInt32() == WmMouseWheel && enabled)
            {
                var mouseData = (MsllHookStruct)Marshal.PtrToStructure(data, typeof(MsllHookStruct));
                if ((mouseData.flags & LlmhfInjected) != 0 && mouseData.extraInfo == InjectedSignature)
                    return CallNextHookEx(hookHandle, code, message, data);

                int delta = unchecked((short)((mouseData.mouseData >> 16) & 0xffff));
                if (delta != 0 && ProcessWheelEvent(delta, now))
                    return new IntPtr(1);
            }
        }

        return CallNextHookEx(hookHandle, code, message, data);
    }

    private static bool ProcessWheelEvent(int delta, long now)
    {
        int direction = Math.Sign(delta);
        if (direction == 0)
            return false;
        bool block = false;

        lock (StateLock)
        {
            int activeLock = adaptiveMode ? adaptiveLockMilliseconds : manualLockMilliseconds;
            ResolveExpiredCandidate(now, activeLock);

            var wheelEvent = new WheelEvent
            {
                Sequence = ++eventSequence,
                TimeMilliseconds = now,
                Direction = direction,
                Delta = delta,
                SincePreviousRawMilliseconds = lastRawAt == 0 ? 0 : now - lastRawAt,
                LockMilliseconds = activeLock
            };
            lastRawAt = now;
            totalEvents++;

            if (lastAcceptedDirection == 0)
            {
                wheelEvent.Outcome = "accepted: initial";
                AcceptDirection(direction, now);
            }
            else if (direction == lastAcceptedDirection)
            {
                if (PendingOpposite.Count > 0)
                    FlushPendingAsGlitch(true);

                wheelEvent.Outcome = "accepted: continuing";
                AcceptDirection(direction, now);
            }
            else
            {
                long sinceAccepted = now - lastAcceptedAt;
                wheelEvent.OppositionGapMilliseconds = (int)Math.Min(Int32.MaxValue, Math.Max(0, sinceAccepted));

                if (sinceAccepted >= activeLock && PendingOpposite.Count == 0)
                {
                    PendingOpposite.Add(wheelEvent);
                    pendingOppositeDirection = direction;
                    pendingOppositeAt = now;
                    pendingAfterPause = true;
                    wheelEvent.Outcome = "HELD: post-pause guard";
                    totalBlocked++;
                    block = true;
                }
                else
                {
                    if (PendingOpposite.Count > 0 &&
                        (pendingOppositeDirection != direction || now - pendingOppositeAt > SustainedReversalGapMilliseconds))
                    {
                        FlushPendingOnExpiry();
                    }

                    PendingOpposite.Add(wheelEvent);
                    pendingOppositeDirection = direction;
                    pendingOppositeAt = now;

                    int requiredTicks = pendingAfterPause ? 2 : SustainedReversalTicks;
                    if (PendingOpposite.Count >= requiredTicks)
                    {
                        PendingInjections.Clear();
                        for (int i = 0; i < PendingOpposite.Count - 1; i++)
                        {
                            WheelEvent held = PendingOpposite[i];
                            held.Outcome = "REPLAYED: reversal lead-in";
                            PendingInjections.Enqueue(held.Delta);
                        }
                        bool wasAfterPause = pendingAfterPause;
                        ClearPendingCandidate();
                        wheelEvent.Outcome = wasAfterPause ? "accepted: reversal after pause" : "accepted: sustained reversal";
                        totalSustainedReversals++;
                        AcceptDirection(direction, now);
                    }
                    else if (!pendingAfterPause && PendingOpposite.Count == 1 && forwardConvertMode && lastAcceptedDirection != 0)
                    {
                        PendingInjections.Enqueue(lastAcceptedDirection * Math.Abs(delta));
                        wheelEvent.InstantConverted = true;
                        totalConverted++;
                        wheelEvent.Outcome = "CONVERTED: instant forward (1/" + requiredTicks + ")";
                        totalBlocked++;
                        block = true;
                    }
                    else
                    {
                        wheelEvent.Outcome = "HELD: pending (" + PendingOpposite.Count + "/" + requiredTicks + ")";
                        totalBlocked++;
                        block = true;
                    }
                }
            }

            AddHistory(wheelEvent);
            if (PendingOpposite.Count > 0 || PendingInjections.Count > 0)
                InjectionWakeEvent.Set();
        }

        return block;
    }

#if TRUEMOUSESCROLL_TESTS
    internal static void ResetForTests(bool adaptive, int manualMilliseconds, bool forwardConvert = true)
    {
        lock (StateLock)
        {
            enabled = true;
            adaptiveMode = adaptive;
            forwardConvertMode = forwardConvert;
            manualLockMilliseconds = manualMilliseconds;
            lastAcceptedDirection = 0;
            lastAcceptedAt = 0;
            eventSequence = 0;
            ResetDiagnostics();
        }
    }

    internal static FilterTestResult ProcessForTests(int delta, long now)
    {
        bool blocked = ProcessWheelEvent(delta, now);
        return BuildTestResult(blocked);
    }

    internal static int[] AdvanceClockForTests(long now)
    {
        lock (StateLock)
        {
            int activeLock = adaptiveMode ? adaptiveLockMilliseconds : manualLockMilliseconds;
            ResolveExpiredCandidate(now, activeLock);
            return DrainInjectionsForTests();
        }
    }

    internal static int[] DrainInjectionsForTests()
    {
        lock (StateLock)
        {
            int[] items = PendingInjections.ToArray();
            PendingInjections.Clear();
            return items;
        }
    }

    internal static int GetInputStructSizeForTests()
    {
        return Marshal.SizeOf(typeof(Input));
    }

    private static FilterTestResult BuildTestResult(bool blocked)
    {
        lock (StateLock)
        {
            int latest = (historyNext - 1 + HistoryCapacity) % HistoryCapacity;
            WheelEvent item = History[latest];
            return new FilterTestResult
            {
                Blocked = blocked,
                Outcome = item.Outcome,
                ActiveLockMilliseconds = adaptiveMode ? adaptiveLockMilliseconds : manualLockMilliseconds,
                ConfirmedBounces = totalConfirmedBounces,
                SustainedReversals = totalSustainedReversals,
                ConvertedGlitches = totalConverted,
                HistoryCount = historyCount,
                InjectedDeltas = DrainInjectionsForTests()
            };
        }
    }

    internal sealed class FilterTestResult
    {
        public bool Blocked;
        public string Outcome;
        public int ActiveLockMilliseconds;
        public long ConfirmedBounces;
        public long SustainedReversals;
        public long ConvertedGlitches;
        public int HistoryCount;
        public int[] InjectedDeltas;
    }
#endif

    private static void AcceptDirection(int direction, long now)
    {
        lastAcceptedDirection = direction;
        lastAcceptedAt = now;
    }

    private static void ResolveExpiredCandidate(long now, int activeLock)
    {
        int holdLimit = pendingAfterPause ? PostPauseGuardMilliseconds : HoldConfirmMilliseconds;
        if (PendingOpposite.Count > 0 && now - pendingOppositeAt >= holdLimit)
            FlushPendingOnExpiry();
    }

    private static void FlushPendingOnExpiry()
    {
        if (pendingAfterPause)
        {
            for (int i = 0; i < PendingOpposite.Count; i++)
            {
                WheelEvent ev = PendingOpposite[i];
                PendingInjections.Enqueue(ev.Delta);
                ev.Outcome = "RELEASED: reversal after pause";
            }
            AcceptDirection(pendingOppositeDirection, pendingOppositeAt);
            ClearPendingCandidate();
        }
        else
        {
            FlushPendingAsGlitch(false);
        }
    }

    private static void FlushPendingAsGlitch(bool confirmedByReturn)
    {
        for (int i = 0; i < PendingOpposite.Count; i++)
        {
            WheelEvent ev = PendingOpposite[i];
            if (forwardConvertMode && lastAcceptedDirection != 0)
            {
                if (!ev.InstantConverted)
                {
                    PendingInjections.Enqueue(lastAcceptedDirection * Math.Abs(ev.Delta));
                    totalConverted++;
                }
                ev.Outcome = confirmedByReturn ? "CONVERTED: confirmed bounce" : "CONVERTED: glitch forward";
            }
            else
            {
                ev.Outcome = confirmedByReturn ? "BLOCKED: confirmed bounce" : "BLOCKED: unconfirmed reversal";
            }

            if (confirmedByReturn)
            {
                ev.ConfirmedBounce = true;
                totalConfirmedBounces++;
                AddBounceSample(ev.OppositionGapMilliseconds);
            }
        }
        ClearPendingCandidate();
    }

    private static void InjectWheelDelta(int delta)
    {
        var input = new Input
        {
            type = InputMouse,
            mi = new MouseInput
            {
                dx = 0,
                dy = 0,
                mouseData = unchecked((uint)delta),
                dwFlags = MouseEventfWheel,
                time = 0,
                dwExtraInfo = InjectedSignature
            }
        };
        SendInput(1, new[] { input }, Marshal.SizeOf(typeof(Input)));
    }

    private static void ClearPendingCandidate()
    {
        PendingOpposite.Clear();
        pendingOppositeDirection = 0;
        pendingOppositeAt = 0;
        pendingAfterPause = false;
    }

    private static void AddHistory(WheelEvent wheelEvent)
    {
        History[historyNext] = wheelEvent;
        historyNext = (historyNext + 1) % HistoryCapacity;
        if (historyCount < HistoryCapacity)
            historyCount++;
    }

    private static void AddBounceSample(int milliseconds)
    {
        if (milliseconds < 0 || milliseconds > MaximumAdaptiveMilliseconds)
            return;

        BounceSamples[bounceSampleNext] = milliseconds;
        bounceSampleNext = (bounceSampleNext + 1) % BounceSampleCapacity;
        if (bounceSampleCount < BounceSampleCapacity)
            bounceSampleCount++;

        if (bounceSampleCount >= 5)
        {
            var sorted = new int[bounceSampleCount];
            Array.Copy(BounceSamples, sorted, bounceSampleCount);
            Array.Sort(sorted);
            int percentileIndex = (int)Math.Ceiling(sorted.Length * 0.90) - 1;
            int target = sorted[Math.Max(0, percentileIndex)] + 25;
            adaptiveLockMilliseconds = Math.Max(MinimumAdaptiveMilliseconds,
                Math.Min(MaximumAdaptiveMilliseconds, target));
        }
    }

    private static void ResetDirectionState()
    {
        lock (StateLock)
        {
            lastAcceptedDirection = 0;
            lastAcceptedAt = 0;
            PendingInjections.Clear();
            ClearPendingCandidate();
        }
    }

    private static void ResetDiagnostics()
    {
        lock (StateLock)
        {
            Array.Clear(History, 0, History.Length);
            Array.Clear(BounceSamples, 0, BounceSamples.Length);
            historyNext = 0;
            historyCount = 0;
            bounceSampleNext = 0;
            bounceSampleCount = 0;
            totalEvents = 0;
            totalBlocked = 0;
            totalConverted = 0;
            totalConfirmedBounces = 0;
            totalSustainedReversals = 0;
            adaptiveLockMilliseconds = 250;
            lastRawAt = 0;
            PendingInjections.Clear();
            ClearPendingCandidate();
        }
    }

    private static string SettingsPath(string fileName)
    {
        return Path.Combine(AppDomain.CurrentDomain.BaseDirectory, fileName);
    }

    private static int ReadManualLockMilliseconds()
    {
        try
        {
            int value;
            if (Int32.TryParse(File.ReadAllText(SettingsPath("lock-ms.txt")).Trim(), out value) &&
                value >= 50 && value <= 2000)
                return value;
        }
        catch { }
        return DefaultLockMilliseconds;
    }

    private static bool ReadAdaptiveMode()
    {
        try
        {
            string value = File.ReadAllText(SettingsPath("mode.txt")).Trim();
            return String.Equals(value, "adaptive", StringComparison.OrdinalIgnoreCase);
        }
        catch { return false; }
    }

    private static bool ReadForwardConvertMode()
    {
        try
        {
            string value = File.ReadAllText(SettingsPath("smooth.txt")).Trim();
            return !String.Equals(value, "off", StringComparison.OrdinalIgnoreCase);
        }
        catch { return true; }
    }

    private static void WriteManualLockMilliseconds(int value)
    {
        try { File.WriteAllText(SettingsPath("lock-ms.txt"), value.ToString()); }
        catch { }
    }

    private static void WriteAdaptiveMode(bool adaptive)
    {
        try { File.WriteAllText(SettingsPath("mode.txt"), adaptive ? "adaptive" : "manual"); }
        catch { }
    }

    private static void WriteForwardConvertMode(bool smooth)
    {
        try { File.WriteAllText(SettingsPath("smooth.txt"), smooth ? "on" : "off"); }
        catch { }
    }

    private static void UpdateTooltip()
    {
        if (trayIcon == null)
            return;

        int activeLock;
        lock (StateLock)
            activeLock = adaptiveMode ? adaptiveLockMilliseconds : manualLockMilliseconds;

        string secondsText = (activeLock / 1000.0).ToString("0.0") + "s";
        string modeLabel = adaptiveMode ? "auto " : (forwardConvertMode ? "active " : "block-only ");
        trayIcon.Text = enabled
            ? "True Mouse Scroll: " + modeLabel + "(" + secondsText + ")"
            : "True Mouse Scroll: paused";
    }

    private static void ShowDiagnostics()
    {
        if (diagnosticsForm == null || diagnosticsForm.IsDisposed)
            diagnosticsForm = new DiagnosticsForm(BuildDiagnosticsReport, ResetDiagnostics);
        diagnosticsForm.Show();
        diagnosticsForm.WindowState = FormWindowState.Normal;
        diagnosticsForm.Activate();
    }

    private static string BuildDiagnosticsReport()
    {
        lock (StateLock)
        {
            long now = RunningTime.ElapsedMilliseconds;
            int activeLock = adaptiveMode ? adaptiveLockMilliseconds : manualLockMilliseconds;
            ResolveExpiredCandidate(now, activeLock);
            int eventsInLastSecond = 0;
            int recentConfirmed = 0;
            int recentBlocked = 0;
            int medianBounce = 0;
            int worstBounce = 0;

            if (bounceSampleCount > 0)
            {
                var sortedSamples = new int[bounceSampleCount];
                Array.Copy(BounceSamples, sortedSamples, bounceSampleCount);
                Array.Sort(sortedSamples);
                medianBounce = sortedSamples[sortedSamples.Length / 2];
                worstBounce = sortedSamples[sortedSamples.Length - 1];
            }

            for (int offset = 0; offset < historyCount; offset++)
            {
                int index = (historyNext - 1 - offset + HistoryCapacity) % HistoryCapacity;
                WheelEvent item = History[index];
                if (item == null)
                    continue;
                if (now - item.TimeMilliseconds <= 1000)
                    eventsInLastSecond++;
                if (item.ConfirmedBounce)
                    recentConfirmed++;
                if (item.Outcome.StartsWith("BLOCKED", StringComparison.Ordinal) ||
                    item.Outcome.StartsWith("CONVERTED", StringComparison.Ordinal))
                    recentBlocked++;
            }

            double recentJankPercent = historyCount == 0 ? 0 : recentConfirmed * 100.0 / historyCount;
            var report = new StringBuilder(12000);
            report.AppendLine("TRUE MOUSE SCROLL - LIVE SCROLL LOG");
            report.AppendLine("=====================================");
            report.AppendLine("Mode:                 " + (adaptiveMode ? "Auto-adjust" : "Fixed wait") + (forwardConvertMode ? " + Auto-fix wrong ticks" : " (Block only)"));
            report.AppendLine("Wait time:            " + (activeLock / 1000.0).ToString("0.0") + " sec (" + activeLock + " ms)");
            report.AppendLine("Bounce samples:       " + bounceSampleCount + " (5 needed for auto-adjust)");
            report.AppendLine("Median bounce timing: " + (bounceSampleCount == 0 ? "n/a" : medianBounce + " ms"));
            report.AppendLine("Worst bounce timing:  " + (bounceSampleCount == 0 ? "n/a" : worstBounce + " ms"));
            report.AppendLine("Current raw rate:     " + eventsInLastSecond + " events/second");
            report.AppendLine("Events since reset:   " + totalEvents);
            report.AppendLine("Glitches caught:      " + totalBlocked);
            report.AppendLine("Auto-fixed forward:   " + totalConverted);
            report.AppendLine("Confirmed bounces:    " + totalConfirmedBounces);
            report.AppendLine("Fast reversals:       " + totalSustainedReversals);
            report.AppendLine("Hook recoveries:      " + Interlocked.Read(ref totalHookRecoveries));
            report.AppendLine("Recent glitch rate:   " + recentJankPercent.ToString("0.0") + "% (confirmed bounces / last " + historyCount + ")");
            report.AppendLine("Recent caught:        " + recentBlocked + " / " + historyCount);
            report.AppendLine();
            report.AppendLine("The newest event is shown first. History exists only in memory.");
            report.AppendLine("SEQ     AGE      DIR   DELTA  GAP    WAIT   RESULT");
            report.AppendLine("---------------------------------------------------------------");

            for (int offset = 0; offset < historyCount; offset++)
            {
                int index = (historyNext - 1 - offset + HistoryCapacity) % HistoryCapacity;
                WheelEvent item = History[index];
                if (item == null)
                    continue;
                report.Append(item.Sequence.ToString().PadLeft(6));
                report.Append("  ");
                report.Append(FormatAge(now - item.TimeMilliseconds).PadLeft(7));
                report.Append("  ");
                report.Append((item.Direction > 0 ? "UP" : "DOWN").PadRight(4));
                report.Append("  ");
                report.Append(item.Delta.ToString().PadLeft(5));
                report.Append("  ");
                report.Append((item.SincePreviousRawMilliseconds + "ms").PadLeft(6));
                report.Append("  ");
                report.Append((item.LockMilliseconds + "ms").PadLeft(6));
                report.Append("  ");
                report.AppendLine(item.Outcome);
            }

            return report.ToString();
        }
    }

    private static string FormatAge(long milliseconds)
    {
        if (milliseconds < 1000)
            return milliseconds + "ms";
        if (milliseconds < 60000)
            return (milliseconds / 1000.0).ToString("0.0") + "s";
        return (milliseconds / 60000.0).ToString("0.0") + "m";
    }

    private static bool StartWorkerThreads()
    {
        shuttingDown = false;
        HookReadyEvent.Reset();

        hookThread = new Thread(HookThreadMain)
        {
            Name = "TrueMouseScroll-Hook",
            IsBackground = true,
            Priority = ThreadPriority.Highest
        };
        hookThread.Start();

        if (!HookReadyEvent.WaitOne(5000) || hookHandle == IntPtr.Zero)
            return false;

        injectionThread = new Thread(InjectionThreadMain)
        {
            Name = "TrueMouseScroll-Inject",
            IsBackground = true,
            Priority = ThreadPriority.AboveNormal
        };
        injectionThread.Start();
        return true;
    }

    private static void HookThreadMain()
    {
        NativeMsg msg;
        PeekMessage(out msg, IntPtr.Zero, 0, 0, 0);
        hookThreadId = GetCurrentThreadId();
        hookHandle = SetHook(HookCallback);
        Interlocked.Exchange(ref lastHookActivityAt, RunningTime.ElapsedMilliseconds);
        HookReadyEvent.Set();

        if (hookHandle == IntPtr.Zero)
            return;

        while (GetMessage(out msg, IntPtr.Zero, 0, 0) > 0)
        {
            if (msg.message == WmAppRehook)
            {
                if (hookHandle != IntPtr.Zero)
                {
                    UnhookWindowsHookEx(hookHandle);
                    hookHandle = IntPtr.Zero;
                }
                hookHandle = SetHook(HookCallback);
                Interlocked.Exchange(ref lastHookActivityAt, RunningTime.ElapsedMilliseconds);
                Interlocked.Increment(ref totalHookRecoveries);
            }
            TranslateMessage(ref msg);
            DispatchMessage(ref msg);
        }

        if (hookHandle != IntPtr.Zero)
        {
            UnhookWindowsHookEx(hookHandle);
            hookHandle = IntPtr.Zero;
        }
    }

    private static void InjectionThreadMain()
    {
        while (!shuttingDown)
        {
            int waitMs = Timeout.Infinite;
            int[] toInject = null;

            lock (StateLock)
            {
                long now = RunningTime.ElapsedMilliseconds;
                if (PendingOpposite.Count > 0)
                {
                    int activeLock = adaptiveMode ? adaptiveLockMilliseconds : manualLockMilliseconds;
                    ResolveExpiredCandidate(now, activeLock);
                }

                if (PendingInjections.Count > 0)
                {
                    toInject = PendingInjections.ToArray();
                    PendingInjections.Clear();
                }
                else if (PendingOpposite.Count > 0)
                {
                    int holdLimit = pendingAfterPause ? PostPauseGuardMilliseconds : HoldConfirmMilliseconds;
                    long holdRemaining = holdLimit - (now - pendingOppositeAt);
                    waitMs = holdRemaining <= 0 ? 0 : (int)Math.Min(Int32.MaxValue, holdRemaining);
                }
            }

            if (toInject != null)
            {
                if (enabled)
                {
                    for (int i = 0; i < toInject.Length; i++)
                        InjectWheelDelta(toInject[i]);
                }
                continue;
            }

            if (waitMs != 0)
                InjectionWakeEvent.WaitOne(waitMs);
        }
    }

    private static void RequestHookReinstall()
    {
        if (hookThreadId != 0 && !shuttingDown)
            PostThreadMessage(hookThreadId, WmAppRehook, IntPtr.Zero, IntPtr.Zero);
    }

    private static void CheckHookHealth()
    {
        Point current;
        if (!GetCursorPos(out current))
            return;

        if (!hasWatchedCursor)
        {
            lastWatchedCursor = current;
            hasWatchedCursor = true;
            return;
        }

        if (current.x != lastWatchedCursor.x || current.y != lastWatchedCursor.y)
        {
            lastWatchedCursor = current;
            long silentFor = RunningTime.ElapsedMilliseconds - Interlocked.Read(ref lastHookActivityAt);
            if (silentFor > 2000)
                RequestHookReinstall();
        }
    }

    private static void OnSessionSwitch(object sender, SessionSwitchEventArgs args)
    {
        if (args.Reason == SessionSwitchReason.SessionUnlock || args.Reason == SessionSwitchReason.ConsoleConnect)
            RequestHookReinstall();
    }

    private static void OnPowerModeChanged(object sender, PowerModeChangedEventArgs args)
    {
        if (args.Mode == PowerModes.Resume)
            RequestHookReinstall();
    }

    private static IntPtr SetHook(LowLevelMouseProc callback)
    {
        using (Process process = Process.GetCurrentProcess())
        using (ProcessModule module = process.MainModule)
            return SetWindowsHookEx(WhMouseLl, callback, GetModuleHandle(module.ModuleName), 0);
    }

    private static void CleanUp()
    {
        shuttingDown = true;
        SystemEvents.SessionSwitch -= OnSessionSwitch;
        SystemEvents.PowerModeChanged -= OnPowerModeChanged;
        InjectionWakeEvent.Set();
        if (statusTimer != null)
        {
            statusTimer.Stop();
            statusTimer.Dispose();
            statusTimer = null;
        }
        if (diagnosticsForm != null && !diagnosticsForm.IsDisposed)
            diagnosticsForm.Dispose();
        if (trayIcon != null)
        {
            trayIcon.Visible = false;
            trayIcon.Dispose();
            trayIcon = null;
        }
        if (hookThreadId != 0)
        {
            PostThreadMessage(hookThreadId, WmQuit, IntPtr.Zero, IntPtr.Zero);
            if (hookThread != null && hookThread.IsAlive)
                hookThread.Join(1000);
            hookThreadId = 0;
        }
        if (injectionThread != null && injectionThread.IsAlive)
            injectionThread.Join(1000);
    }

    private sealed class WheelEvent
    {
        public long Sequence;
        public long TimeMilliseconds;
        public int Direction;
        public int Delta;
        public long SincePreviousRawMilliseconds;
        public int OppositionGapMilliseconds;
        public int LockMilliseconds;
        public string Outcome;
        public bool ConfirmedBounce;
        public bool InstantConverted;
    }

    private sealed class DiagnosticsForm : Form
    {
        private readonly Func<string> reportProvider;
        private readonly Action resetAction;
        private readonly TextBox reportBox;
        private readonly System.Windows.Forms.Timer refreshTimer;

        public DiagnosticsForm(Func<string> reportProvider, Action resetAction)
        {
            this.reportProvider = reportProvider;
            this.resetAction = resetAction;
            Text = "True Mouse Scroll — Live Scroll Log";
            StartPosition = FormStartPosition.CenterScreen;
            ClientSize = new Size(900, 620);
            MinimumSize = new Size(650, 400);

            reportBox = new TextBox
            {
                Dock = DockStyle.Fill,
                Multiline = true,
                ReadOnly = true,
                WordWrap = false,
                ScrollBars = ScrollBars.Both,
                Font = new Font("Consolas", 9.0f),
                BackColor = SystemColors.Window
            };

            var buttons = new FlowLayoutPanel
            {
                Dock = DockStyle.Bottom,
                Height = 42,
                FlowDirection = FlowDirection.LeftToRight,
                Padding = new Padding(6)
            };
            var copyButton = new Button { Text = "Copy report", AutoSize = true };
            copyButton.Click += delegate { Clipboard.SetText(reportBox.Text); };
            var resetButton = new Button { Text = "Reset log", AutoSize = true };
            resetButton.Click += delegate { resetAction(); RefreshReport(); };
            var closeButton = new Button { Text = "Close", AutoSize = true };
            closeButton.Click += delegate { Hide(); };
            buttons.Controls.Add(copyButton);
            buttons.Controls.Add(resetButton);
            buttons.Controls.Add(closeButton);

            Controls.Add(reportBox);
            Controls.Add(buttons);
            FormClosing += delegate(object sender, FormClosingEventArgs args)
            {
                if (args.CloseReason == CloseReason.UserClosing)
                {
                    args.Cancel = true;
                    Hide();
                }
            };

            refreshTimer = new System.Windows.Forms.Timer { Interval = 500 };
            refreshTimer.Tick += delegate { RefreshReport(); };
            refreshTimer.Start();
            RefreshReport();
        }

        private void RefreshReport()
        {
            int selectionStart = reportBox.SelectionStart;
            reportBox.Text = reportProvider();
            reportBox.SelectionStart = Math.Min(selectionStart, reportBox.TextLength);
            reportBox.SelectionLength = 0;
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing && refreshTimer != null)
                refreshTimer.Dispose();
            base.Dispose(disposing);
        }
    }

    private delegate IntPtr LowLevelMouseProc(int code, IntPtr message, IntPtr data);

    [StructLayout(LayoutKind.Sequential)]
    private struct Point { public int x; public int y; }

    [StructLayout(LayoutKind.Sequential)]
    private struct MsllHookStruct
    {
        public Point point;
        public uint mouseData;
        public uint flags;
        public uint time;
        public IntPtr extraInfo;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct MouseInput
    {
        public int dx;
        public int dy;
        public uint mouseData;
        public uint dwFlags;
        public uint time;
        public IntPtr dwExtraInfo;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct Input
    {
        public uint type;
        public MouseInput mi;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct NativeMsg
    {
        public IntPtr hwnd;
        public uint message;
        public IntPtr wParam;
        public IntPtr lParam;
        public uint time;
        public Point pt;
    }

    [DllImport("user32.dll", SetLastError = true)]
    private static extern IntPtr SetWindowsHookEx(int hookId, LowLevelMouseProc callback, IntPtr module, uint threadId);

    [DllImport("user32.dll")]
    private static extern bool UnhookWindowsHookEx(IntPtr hook);

    [DllImport("user32.dll")]
    private static extern IntPtr CallNextHookEx(IntPtr hook, int code, IntPtr message, IntPtr data);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern uint SendInput(uint nInputs, Input[] pInputs, int cbSize);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern int GetMessage(out NativeMsg lpMsg, IntPtr hWnd, uint wMsgFilterMin, uint wMsgFilterMax);

    [DllImport("user32.dll")]
    private static extern bool PeekMessage(out NativeMsg lpMsg, IntPtr hWnd, uint wMsgFilterMin, uint wMsgFilterMax, uint wRemoveMsg);

    [DllImport("user32.dll")]
    private static extern bool TranslateMessage(ref NativeMsg lpMsg);

    [DllImport("user32.dll")]
    private static extern IntPtr DispatchMessage(ref NativeMsg lpMsg);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool PostThreadMessage(uint idThread, uint msg, IntPtr wParam, IntPtr lParam);

    [DllImport("user32.dll")]
    private static extern bool GetCursorPos(out Point lpPoint);

    [DllImport("kernel32.dll")]
    private static extern uint GetCurrentThreadId();

    [DllImport("kernel32.dll", CharSet = CharSet.Auto, SetLastError = true)]
    private static extern IntPtr GetModuleHandle(string moduleName);
}
