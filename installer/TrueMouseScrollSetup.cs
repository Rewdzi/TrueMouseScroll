using System;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows.Forms;
using Microsoft.Win32;

[assembly: AssemblyTitle("True Mouse Scroll Setup")]
[assembly: AssemblyDescription("Installer for True Mouse Scroll")]
[assembly: AssemblyCompany("Rewdzi")]
[assembly: AssemblyProduct("True Mouse Scroll")]
[assembly: AssemblyCopyright("Copyright © 2026 Rewdzi")]
[assembly: AssemblyVersion("1.0.1.0")]
[assembly: AssemblyFileVersion("1.0.1.0")]

internal static class TrueMouseScrollSetup
{
    private const string ProductName = "True Mouse Scroll";
    private const string FolderName = "TrueMouseScroll";
    private const string ProductVersion = "1.0.1";
    private const string RunKeyPath = @"Software\Microsoft\Windows\CurrentVersion\Run";
    private const string UninstallKeyPath = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\TrueMouseScroll";

    [STAThread]
    private static void Main(string[] args)
    {
        if (args.Length >= 2 && String.Equals(args[0], "--cleanup", StringComparison.OrdinalIgnoreCase))
        {
            CleanupInstallation(args[1]);
            return;
        }

        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);

        if (args.Length > 0 && String.Equals(args[0], "--uninstall", StringComparison.OrdinalIgnoreCase))
        {
            Uninstall();
            return;
        }

        Application.Run(new SetupForm());
    }

    private static string InstallDirectory
    {
        get { return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Programs", FolderName); }
    }

    private static string InstalledExecutable
    {
        get { return Path.Combine(InstallDirectory, "TrueMouseScroll.exe"); }
    }

    private static void Install(bool startWithWindows, bool launchAfterInstall)
    {
        Directory.CreateDirectory(InstallDirectory);
        StopRunningApplication();

        ExtractResource("TrueMouseScroll.Payload.exe", InstalledExecutable);
        ExtractResource("TrueMouseScroll.Payload.README.md", Path.Combine(InstallDirectory, "README.md"));
        ExtractResource("TrueMouseScroll.Payload.LICENSE", Path.Combine(InstallDirectory, "LICENSE"));

        string installedSetup = Path.Combine(InstallDirectory, "TrueMouseScrollSetup.exe");
        if (!String.Equals(Path.GetFullPath(Application.ExecutablePath), Path.GetFullPath(installedSetup), StringComparison.OrdinalIgnoreCase))
            File.Copy(Application.ExecutablePath, installedSetup, true);

        using (RegistryKey runKey = Registry.CurrentUser.CreateSubKey(RunKeyPath))
        {
            if (startWithWindows)
                runKey.SetValue(FolderName, "\"" + InstalledExecutable + "\" --startup", RegistryValueKind.String);
            else
                runKey.DeleteValue(FolderName, false);
        }

        using (RegistryKey uninstallKey = Registry.CurrentUser.CreateSubKey(UninstallKeyPath))
        {
            uninstallKey.SetValue("DisplayName", ProductName, RegistryValueKind.String);
            uninstallKey.SetValue("DisplayVersion", ProductVersion, RegistryValueKind.String);
            uninstallKey.SetValue("Publisher", "Rewdzi", RegistryValueKind.String);
            uninstallKey.SetValue("InstallLocation", InstallDirectory, RegistryValueKind.String);
            uninstallKey.SetValue("DisplayIcon", InstalledExecutable, RegistryValueKind.String);
            uninstallKey.SetValue("UninstallString", "\"" + installedSetup + "\" --uninstall", RegistryValueKind.String);
            uninstallKey.SetValue("NoModify", 1, RegistryValueKind.DWord);
            uninstallKey.SetValue("NoRepair", 1, RegistryValueKind.DWord);
            uninstallKey.SetValue("EstimatedSize", 256, RegistryValueKind.DWord);
        }

        if (launchAfterInstall)
            Process.Start(new ProcessStartInfo(InstalledExecutable) { UseShellExecute = true });
    }

    private static void ExtractResource(string resourceName, string destination)
    {
        using (Stream input = Assembly.GetExecutingAssembly().GetManifestResourceStream(resourceName))
        {
            if (input == null)
                throw new InvalidOperationException("Installer resource is missing: " + resourceName);
            using (FileStream output = new FileStream(destination, FileMode.Create, FileAccess.Write, FileShare.None))
                input.CopyTo(output);
        }
    }

    private static void StopRunningApplication()
    {
        foreach (Process process in Process.GetProcessesByName("TrueMouseScroll"))
        {
            try
            {
                process.Kill();
                process.WaitForExit(3000);
            }
            catch { }
            finally { process.Dispose(); }
        }
    }

    private static void Uninstall()
    {
        DialogResult answer = MessageBox.Show(
            "Remove True Mouse Scroll and its automatic-start entry?",
            "Uninstall True Mouse Scroll",
            MessageBoxButtons.YesNo,
            MessageBoxIcon.Question);
        if (answer != DialogResult.Yes)
            return;

        try
        {
            StopRunningApplication();
            using (RegistryKey runKey = Registry.CurrentUser.CreateSubKey(RunKeyPath))
                runKey.DeleteValue(FolderName, false);
            Registry.CurrentUser.DeleteSubKeyTree(UninstallKeyPath, false);

            string cleanupPath = Path.Combine(Path.GetTempPath(), "TrueMouseScrollCleanup-" + Guid.NewGuid().ToString("N") + ".exe");
            File.Copy(Application.ExecutablePath, cleanupPath, true);
            Process.Start(new ProcessStartInfo(cleanupPath, "--cleanup \"" + InstallDirectory + "\"")
            {
                UseShellExecute = false,
                CreateNoWindow = true
            });
        }
        catch (Exception error)
        {
            MessageBox.Show(error.Message, "True Mouse Scroll uninstall failed", MessageBoxButtons.OK, MessageBoxIcon.Error);
        }
    }

    private static void CleanupInstallation(string requestedDirectory)
    {
        Thread.Sleep(1000);
        try
        {
            string expected = Path.GetFullPath(InstallDirectory).TrimEnd(Path.DirectorySeparatorChar);
            string requested = Path.GetFullPath(requestedDirectory).TrimEnd(Path.DirectorySeparatorChar);
            if (!String.Equals(expected, requested, StringComparison.OrdinalIgnoreCase))
                return;

            if (Directory.Exists(requested))
                Directory.Delete(requested, true);
        }
        catch { }
        finally
        {
            MoveFileEx(Application.ExecutablePath, null, 0x4);
        }
    }

    private sealed class SetupForm : Form
    {
        private readonly CheckBox startupCheckBox;
        private readonly CheckBox launchCheckBox;
        private readonly Button installButton;

        public SetupForm()
        {
            Text = "Install True Mouse Scroll";
            Icon = LoadApplicationIcon();
            StartPosition = FormStartPosition.CenterScreen;
            FormBorderStyle = FormBorderStyle.FixedDialog;
            MaximizeBox = false;
            MinimizeBox = false;
            ClientSize = new Size(490, 255);

            var title = new Label
            {
                Text = "True Mouse Scroll",
                Font = new Font(SystemFonts.MessageBoxFont.FontFamily, 20, FontStyle.Bold),
                AutoSize = true,
                Location = new Point(24, 20)
            };
            var description = new Label
            {
                Text = "Automatically fixes wrong-direction scroll ticks from a worn mouse wheel by flipping glitches back into your true scroll direction.\r\n\r\nInstalls only for your Windows account. Administrator rights are not required.",
                AutoSize = false,
                Size = new Size(440, 75),
                Location = new Point(27, 62)
            };
            startupCheckBox = new CheckBox
            {
                Text = "Start True Mouse Scroll automatically when I sign in",
                Checked = true,
                AutoSize = true,
                Location = new Point(30, 145)
            };
            launchCheckBox = new CheckBox
            {
                Text = "Launch True Mouse Scroll after installation",
                Checked = true,
                AutoSize = true,
                Location = new Point(30, 173)
            };
            installButton = new Button
            {
                Text = "Install",
                Size = new Size(92, 30),
                Location = new Point(280, 210)
            };
            var cancelButton = new Button
            {
                Text = "Cancel",
                Size = new Size(92, 30),
                Location = new Point(378, 210),
                DialogResult = DialogResult.Cancel
            };

            installButton.Click += InstallButtonClick;
            Controls.Add(title);
            Controls.Add(description);
            Controls.Add(startupCheckBox);
            Controls.Add(launchCheckBox);
            Controls.Add(installButton);
            Controls.Add(cancelButton);
            AcceptButton = installButton;
            CancelButton = cancelButton;
        }

        private void InstallButtonClick(object sender, EventArgs args)
        {
            installButton.Enabled = false;
            try
            {
                Install(startupCheckBox.Checked, launchCheckBox.Checked);
                MessageBox.Show("True Mouse Scroll was installed successfully.", "True Mouse Scroll", MessageBoxButtons.OK, MessageBoxIcon.Information);
                Close();
            }
            catch (Exception error)
            {
                MessageBox.Show(error.Message, "True Mouse Scroll installation failed", MessageBoxButtons.OK, MessageBoxIcon.Error);
                installButton.Enabled = true;
            }
        }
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

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern bool MoveFileEx(string existingFileName, string newFileName, int flags);
}
