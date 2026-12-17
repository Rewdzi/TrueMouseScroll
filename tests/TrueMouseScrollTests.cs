using System;
using System.Globalization;
using System.IO;

internal static class TrueMouseScrollTests
{
    private static int failures;

    public static int Main(string[] args)
    {
        Run("same-direction events pass immediately", SameDirectionPasses);
        Run("isolated reverse tick converts instantly with zero delay", IsolatedBounceIsBlocked);
        Run("double-tick glitch converts 1-for-1 without flipping direction", DoubleBounceConvertsForward);
        Run("continued reverse input becomes intentional reversal with lead-in replay", SustainedReversalPasses);
        Run("reverse input after a pause releases cleanly", SlowReversalPasses);
        Run("swipe-start glitch after a long pause is caught and converted", PostPauseSwipeStartGlitchIsCaught);
        Run("intentional 2-tick swipe after a pause reverses immediately", PostPauseDoubleTickReversesImmediately);
        Run("slow deliberate reversal cannot get trapped by forward-convert", SlowReversalNeverTrapped);
        Run("Win32 INPUT struct size matches platform ABI", InputStructSizeMatchesAbi);
        Run("adaptive timing learns the 90th percentile plus margin", AdaptiveTimingLearns);
        Run("adaptive timing reaches both safety bounds", AdaptiveTimingUsesBounds);
        Run("diagnostic history remains capped at 100 events", HistoryIsBounded);

        if (args.Length == 1)
            Run("recorded faulty-mouse trace replays as expected", delegate { ReplayTrace(args[0]); });
        else
            Fail("recorded faulty-mouse trace replays as expected", "Trace path argument is missing.");

        Console.WriteLine();
        Console.WriteLine(failures == 0 ? "All True Mouse Scroll tests passed." : failures + " test(s) failed.");
        return failures == 0 ? 0 : 1;
    }

    private static void SameDirectionPasses()
    {
        TrueMouseScroll.ResetForTests(false, 250);
        Assert(!TrueMouseScroll.ProcessForTests(-120, 100).Blocked, "initial event should pass");
        Assert(!TrueMouseScroll.ProcessForTests(-120, 108).Blocked, "same-direction event should pass");
    }

    private static void IsolatedBounceIsBlocked()
    {
        TrueMouseScroll.ResetForTests(false, 1200, true);
        TrueMouseScroll.ProcessForTests(-120, 100);
        TrueMouseScroll.FilterTestResult suspect = TrueMouseScroll.ProcessForTests(120, 140);
        Assert(suspect.Blocked, "isolated reverse tick should be blocked");
        Assert(suspect.InjectedDeltas.Length == 1 && suspect.InjectedDeltas[0] == -120,
            "first reverse tick during active scrolling should convert forward immediately");
        TrueMouseScroll.FilterTestResult recovery = TrueMouseScroll.ProcessForTests(-120, 148);
        Assert(!recovery.Blocked, "return to the original direction should pass");
        Assert(recovery.ConfirmedBounces == 1, "bounce should be confirmed by the return event");
        Assert(recovery.InjectedDeltas.Length == 0, "already-converted tick must not double-emit");
    }

    private static void DoubleBounceConvertsForward()
    {
        TrueMouseScroll.ResetForTests(false, 1200, true);
        TrueMouseScroll.ProcessForTests(120, 100);
        TrueMouseScroll.FilterTestResult first = TrueMouseScroll.ProcessForTests(-120, 320);
        Assert(first.Blocked && first.InjectedDeltas.Length == 1 && first.InjectedDeltas[0] == 120,
            "first glitch tick should convert 1-for-1 with zero delay");
        TrueMouseScroll.FilterTestResult second = TrueMouseScroll.ProcessForTests(-120, 350);
        Assert(second.Blocked && second.InjectedDeltas.Length == 0, "second glitch tick held pending 3rd tick");
        int[] flushed = TrueMouseScroll.AdvanceClockForTests(420);
        Assert(flushed.Length == 1 && flushed[0] == 120,
            "after 65ms hold, only the second glitch tick should convert 1-for-1");
        TrueMouseScroll.FilterTestResult nextUp = TrueMouseScroll.ProcessForTests(120, 620);
        Assert(!nextUp.Blocked, "direction lock must remain UP after double-tick glitch");
    }

    private static void SustainedReversalPasses()
    {
        TrueMouseScroll.ResetForTests(false, 1200, true);
        TrueMouseScroll.ProcessForTests(-120, 100);
        Assert(TrueMouseScroll.ProcessForTests(120, 140).Blocked, "first reverse tick should be held");
        Assert(TrueMouseScroll.ProcessForTests(120, 170).Blocked, "second reverse tick should be held");
        TrueMouseScroll.FilterTestResult result = TrueMouseScroll.ProcessForTests(120, 200);
        Assert(!result.Blocked, "third consecutive reverse tick should pass");
        Assert(result.SustainedReversals == 1, "sustained reversal should be counted");
        Assert(result.InjectedDeltas.Length == 2 && result.InjectedDeltas[0] == 120 && result.InjectedDeltas[1] == 120,
            "held lead-in ticks should replay in the new direction");
    }

    private static void SlowReversalPasses()
    {
        TrueMouseScroll.ResetForTests(false, 1200, true);
        TrueMouseScroll.ProcessForTests(-120, 100);
        TrueMouseScroll.FilterTestResult held = TrueMouseScroll.ProcessForTests(120, 1350);
        Assert(held.Blocked, "first opposite tick after pause should be briefly guarded");
        int[] released = TrueMouseScroll.AdvanceClockForTests(1450);
        Assert(released.Length == 1 && released[0] == 120, "single deliberate tick after pause should release in new direction");
    }

    private static void PostPauseSwipeStartGlitchIsCaught()
    {
        TrueMouseScroll.ResetForTests(false, 1200, true);
        TrueMouseScroll.ProcessForTests(120, 100);
        Assert(TrueMouseScroll.ProcessForTests(-120, 3000).Blocked, "glitch after long pause should be guarded");
        TrueMouseScroll.FilterTestResult realUp = TrueMouseScroll.ProcessForTests(120, 3070);
        Assert(!realUp.Blocked, "real UP tick should pass immediately");
        Assert(realUp.InjectedDeltas.Length == 1 && realUp.InjectedDeltas[0] == 120,
            "post-pause swipe-start glitch should convert forward to UP");
    }

    private static void PostPauseDoubleTickReversesImmediately()
    {
        TrueMouseScroll.ResetForTests(false, 1200, true);
        TrueMouseScroll.ProcessForTests(120, 100);
        Assert(TrueMouseScroll.ProcessForTests(-120, 3000).Blocked, "first tick after pause held briefly");
        TrueMouseScroll.FilterTestResult second = TrueMouseScroll.ProcessForTests(-120, 3025);
        Assert(!second.Blocked, "second consecutive tick after pause should reverse immediately");
        Assert(second.InjectedDeltas.Length == 1 && second.InjectedDeltas[0] == -120,
            "first held tick should replay in new direction");
    }

    private static void SlowReversalNeverTrapped()
    {
        TrueMouseScroll.ResetForTests(false, 1200, true);
        TrueMouseScroll.ProcessForTests(120, 100);
        Assert(TrueMouseScroll.ProcessForTests(-120, 500).Blocked, "tick at +400ms held");
        TrueMouseScroll.AdvanceClockForTests(600);
        Assert(TrueMouseScroll.ProcessForTests(-120, 900).Blocked, "tick at +800ms held");
        TrueMouseScroll.AdvanceClockForTests(1000);
        Assert(TrueMouseScroll.ProcessForTests(-120, 1310).Blocked, "tick past 1200ms briefly guarded");
        int[] released = TrueMouseScroll.AdvanceClockForTests(1410);
        Assert(released.Length == 1 && released[0] == -120, "tick past 1200ms must release in new direction");
    }

    private static void InputStructSizeMatchesAbi()
    {
        int expected = IntPtr.Size == 8 ? 40 : 28;
        int actual = TrueMouseScroll.GetInputStructSizeForTests();
        Assert(actual == expected, "expected INPUT size " + expected + " but got " + actual);
    }

    private static void AdaptiveTimingLearns()
    {
        TrueMouseScroll.ResetForTests(true, 250);
        long now = 100;
        TrueMouseScroll.ProcessForTests(-120, now);
        foreach (int gap in new[] { 40, 50, 60, 70, 80 })
        {
            now += gap;
            Assert(TrueMouseScroll.ProcessForTests(120, now).Blocked, "training bounce should be blocked");
            now += 8;
            TrueMouseScroll.ProcessForTests(-120, now);
        }
        TrueMouseScroll.FilterTestResult result = TrueMouseScroll.ProcessForTests(-120, now + 8);
        Assert(result.ActiveLockMilliseconds == 105, "expected 80 ms p90 + 25 ms margin");
    }

    private static void AdaptiveTimingUsesBounds()
    {
        TrueMouseScroll.ResetForTests(true, 250);
        long now = 100;
        TrueMouseScroll.ProcessForTests(-120, now);
        for (int i = 0; i < 5; i++)
        {
            now += 8;
            TrueMouseScroll.ProcessForTests(120, now);
            now += 8;
            TrueMouseScroll.ProcessForTests(-120, now);
        }
        Assert(TrueMouseScroll.ProcessForTests(-120, now + 8).ActiveLockMilliseconds == 60,
            "short bounce samples should clamp to 60 ms");

        TrueMouseScroll.ResetForTests(true, 250);
        now = 100;
        TrueMouseScroll.ProcessForTests(-120, now);
        TrainAtGap(ref now, 240, 5);
        TrainAtGap(ref now, 260, 5);
        TrainAtGap(ref now, 280, 5);
        Assert(TrueMouseScroll.ProcessForTests(-120, now + 8).ActiveLockMilliseconds == 300,
            "progressively longer bounce samples should reach the 300 ms ceiling");
    }

    private static void TrainAtGap(ref long now, int gap, int count)
    {
        for (int i = 0; i < count; i++)
        {
            now += gap;
            TrueMouseScroll.ProcessForTests(120, now);
            now += 8;
            TrueMouseScroll.ProcessForTests(-120, now);
        }
    }

    private static void HistoryIsBounded()
    {
        TrueMouseScroll.ResetForTests(false, 250);
        TrueMouseScroll.FilterTestResult result = null;
        for (int i = 0; i < 125; i++)
            result = TrueMouseScroll.ProcessForTests(-120, 100 + i * 8);
        Assert(result != null && result.HistoryCount == 100, "history should retain exactly the newest 100 events");
    }

    private static void ReplayTrace(string path)
    {
        if (!File.Exists(path))
            throw new InvalidOperationException("Trace file was not found: " + path);

        TrueMouseScroll.ResetForTests(false, 81, false);
        long now = 1000;
        int rows = 0;
        int emittedIntended = 0;
        foreach (string rawLine in File.ReadAllLines(path))
        {
            string line = rawLine.Trim();
            if (line.Length == 0 || line.StartsWith("#", StringComparison.Ordinal) ||
                line.StartsWith("gap_ms", StringComparison.OrdinalIgnoreCase))
                continue;

            string[] fields = line.Split(',');
            if (fields.Length < 3)
                throw new InvalidOperationException("Invalid trace row: " + line);
            now += Int32.Parse(fields[0], CultureInfo.InvariantCulture);
            int delta = Int32.Parse(fields[1], CultureInfo.InvariantCulture);
            bool expectedBlocked = Boolean.Parse(fields[2]);
            TrueMouseScroll.FilterTestResult result = TrueMouseScroll.ProcessForTests(delta, now);
            if (expectedBlocked)
                Assert(result.Blocked, "trace row " + (rows + 1) + " false tick must be blocked");
            if (!result.Blocked)
                emittedIntended++;
            emittedIntended += result.InjectedDeltas.Length;
            rows++;
        }

        Assert(rows == 27, "expected 27 recorded events");
        Assert(emittedIntended == 25, "expected all 25 intended events to be emitted (got " + emittedIntended + ")");
        TrueMouseScroll.FilterTestResult final = TrueMouseScroll.ProcessForTests(-120, now + 8);
        Assert(final.ConfirmedBounces == 2, "both recorded reverse ticks should be confirmed as bounce");
    }

    private static void Run(string name, Action test)
    {
        try
        {
            test();
            Console.WriteLine("PASS  " + name);
        }
        catch (Exception error)
        {
            Fail(name, error.Message);
        }
    }

    private static void Assert(bool condition, string message)
    {
        if (!condition)
            throw new InvalidOperationException(message);
    }

    private static void Fail(string name, string message)
    {
        failures++;
        Console.WriteLine("FAIL  " + name + ": " + message);
    }
}
