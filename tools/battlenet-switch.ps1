# Switches Battle.net between the installed Warcraft II Remastered and the test copy.
#
# The easy way: double-click switch-game.cmd beside this file. It says which game is in use,
# asks, and switches to the other one.
#
#   powershell -ExecutionPolicy Bypass -File tools\battlenet-switch.ps1               (the other one)
#   powershell -ExecutionPolicy Bypass -File tools\battlenet-switch.ps1 -To copy
#   powershell -ExecutionPolicy Bypass -File tools\battlenet-switch.ps1 -To stock
#   powershell -ExecutionPolicy Bypass -File tools\battlenet-switch.ps1 -To status    (only looks)
#   powershell -ExecutionPolicy Bypass -File tools\battlenet-switch.ps1 -To accounts  (pick again)
#
# How it works. Battle.net only starts the game in the one folder it has on record. So that
# folder is made a link (W2R-in-use in the user's folder), and a switch points the link at the
# installed game or at the test copy. Battle.net keeps looking in the same place, and neither
# game folder is renamed or changed by a switch.
#
# The first run sets that up, and needs "Locate the game" in Battle.net one last time: the folder
# Battle.net has on record is set aside under another name for a minute, because Battle.net only
# offers "Locate the game" while that folder is gone. The script waits, then puts it back.
# If the installed game is still parked under "... (stock, parked)" from the older way of
# switching, it is given its own name back; that step asks for administrator rights.
#
# Five things ride along with a switch:
#   - going to the copy, the Mod Loader's part in the game (x86\version.dll) is copied from the
#     installed game if the copy's is older. The old file is kept beside it as a .bak. It is
#     never copied the other way.
#   - the Mod Loader app is told to look for the game through the link (cache\game_dir.txt in
#     its folder under Saved Games), but only if what it remembers is one of the known folders.
#   - the Mod Loader's list of pictures to read ahead (cache\load-order.txt in the same folder).
#     The loader writes it by full path, and both games share that folder. Left as it is after a
#     switch, the loader reads the other game's pictures ahead at every map loading, the game
#     never takes them, and about 470 MB stay in memory each time (seen 2026-12-06: the third
#     loading in one launch had no room left). So each game keeps its own list: the one in use is
#     put away under the game it belongs to (load-order.main.txt, load-order.test-copy.txt) and
#     the other game's is put back. With none to put back the loader starts a new one.
#   - the Warcraft I Port plugin (w1r-port): switched off for Main and on for the test copy, with
#     the Mod Loader app's own disable and enable commands.
#   - the Battle.net account. Battle.net signs in with the first of its saved accounts, so the
#     account picked for the game being switched to is moved to the front of that list
#     (Battle.net.config, kept as Battle.net.config.before-switch first). The picks are asked for
#     once and kept in a file under AppData\Local\W2R-switch. No password is read or written.

param(
    [ValidateSet('other', 'copy', 'stock', 'status', 'accounts')][string]$To = 'other',
    [string]$Install = 'C:\Program Files (x86)\Warcraft II Remastered',
    [string]$Copy = "$env:USERPROFILE\W2R-test-copy",
    [string]$Link = "$env:USERPROFILE\W2R-in-use",
    [string]$Root = "$env:USERPROFILE\Saved Games\Warcraft2Remastered\w2r",
    [string]$BnetConfig = "$env:APPDATA\Battle.net\Battle.net.config",
    [string]$BnetApp = 'C:\Program Files (x86)\Battle.net\Battle.net Launcher.exe',
    [string]$AgentDb = "$env:ProgramData\Battle.net\Agent\product.db",
    [string]$Picks = "$env:LOCALAPPDATA\W2R-switch\accounts.txt",
    # The Mod Loader app, for switching a plugin on and off. Where it is left out: the installed game's.
    [string]$Loader = '',
    [switch]$Yes,
    # Set by switch-game.cmd, so that its window closes once the work has moved to a new one.
    [switch]$FromCmd,
    # For trying the script on made-up folders: no running program is looked at, closed or started.
    [switch]$Trial
)

$Parked = "$Install (stock, parked)"
$CopyAside = "$Copy (set aside)"
if (-not $Loader) { $Loader = Join-Path $Install 'mods\W2R Mod Loader\w2r-loader.exe' }
# The plugin that is on in the test copy and off in Main.
$PortPlugin = 'w1r-port'

# ---------------------------------------------------------------- folders and the link

function Test-SamePath {
    param([string]$A, [string]$B)
    if (-not $A -or -not $B) { return $false }
    return $A.TrimEnd('\') -ieq $B.TrimEnd('\')
}

# What is at a path: 'none', 'link' or 'folder'.
function Get-Place {
    param([string]$Path)
    $item = Get-Item -LiteralPath $Path -Force -ErrorAction SilentlyContinue
    if ($null -eq $item) { return 'none' }
    if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { return 'link' }
    return 'folder'
}

function Get-LinkTarget {
    param([string]$Link)
    if ((Get-Place $Link) -ne 'link') { return $null }
    $target = @((Get-Item -LiteralPath $Link -Force).Target)[0]
    if (-not $target) { return $null }
    $target = [string]$target
    if ($target.StartsWith('\??\')) { $target = $target.Substring(4) }
    return $target
}

# Points the link at a folder. A real folder at the link's place is never touched.
function Set-Link {
    param([string]$Link, [string]$Target)
    $place = Get-Place $Link
    if ($place -eq 'folder') { throw "$Link is a real folder, not a link. It was left alone." }
    if (-not (Test-Path -LiteralPath $Target -PathType Container)) { throw "$Target is not there." }
    # Deleting a link this way takes the link away and leaves what it pointed at.
    if ($place -eq 'link') { [IO.Directory]::Delete($Link, $false) }
    New-Item -ItemType Junction -Path $Link -Target $Target -ErrorAction Stop | Out-Null
}

# How things stand:
#   'stock' / 'copy'          the link is there and points at that game
#   'elsewhere'               the link points at some other folder
#   'blocked'                 a real folder sits where the link belongs
#   'stock-old' / 'copy-old'  no link yet; the installed game is in place / parked (the older way)
#   'both'                    the installed game is parked and something is in its place again
#   'none'                    no installed game found
function Get-Layout {
    param([string]$Install, [string]$Parked, [string]$Copy, [string]$Link)
    $here = Test-Path -LiteralPath $Install
    $away = Test-Path -LiteralPath $Parked
    if ($here -and $away) { return 'both' }
    $place = Get-Place $Link
    if ($place -eq 'folder') { return 'blocked' }
    if ($place -eq 'link') {
        $target = Get-LinkTarget $Link
        if (Test-SamePath $target $Copy) { return 'copy' }
        if (Test-SamePath $target $Install) { return 'stock' }
        return 'elsewhere'
    }
    if ($here) { return 'stock-old' }
    if ($away) { return 'copy-old' }
    return 'none'
}

# The folder Battle.net has on record for the game, if it is one of the folders given. Battle.net
# keeps it in a small database of its own, which is only read here. Nothing if it cannot be told.
function Get-BattleNetFolder {
    param([string]$AgentDb, [string[]]$Candidates)
    if (-not (Test-Path -LiteralPath $AgentDb)) { return $null }
    $latin = [Text.Encoding]::GetEncoding(28591)
    try {
        $stream = New-Object IO.FileStream($AgentDb, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::ReadWrite)
        try {
            $bytes = New-Object byte[] $stream.Length
            [void]$stream.Read($bytes, 0, $bytes.Length)
        } finally { $stream.Dispose() }
    } catch { return $null }
    $text = $latin.GetString($bytes)
    $found = @()
    # Longest first, and what is found is blanked, so that a folder whose name begins with
    # another's (the parked install) is not taken for the other.
    foreach ($candidate in ($Candidates | Sort-Object { $_.Length } -Descending)) {
        $needle = $latin.GetString([Text.Encoding]::UTF8.GetBytes($candidate.TrimEnd('\').Replace('\', '/')))
        $at = $text.IndexOf($needle, [StringComparison]::OrdinalIgnoreCase)
        if ($at -lt 0) { continue }
        $found += $candidate
        while ($at -ge 0) {
            $text = $text.Remove($at, $needle.Length).Insert($at, ('#' * $needle.Length))
            $at = $text.IndexOf($needle, [StringComparison]::OrdinalIgnoreCase)
        }
    }
    if ($found.Count -eq 1) { return $found[0] }
    return $null
}

# Which game Battle.net starts now: 'stock', 'copy', or nothing when it cannot be told. Battle.net's
# own record decides while it is not at the link yet; after that, where the link points.
function Get-ActiveGame {
    param([string]$Install, [string]$Parked, [string]$Copy, [string]$Link, [string]$AgentDb)
    $record = Get-BattleNetFolder $AgentDb @($Link, $Copy, $Install, $Parked)
    if (Test-SamePath $record $Copy) { return 'copy' }
    if (Test-SamePath $record $Install) { return 'stock' }
    switch (Get-Layout $Install $Parked $Copy $Link) {
        'stock' { return 'stock' }
        'stock-old' { return 'stock' }
        'copy' { return 'copy' }
        'copy-old' { return 'copy' }
    }
    return $null
}

# ---------------------------------------------------------------- the Mod Loader

# The Mod Loader's version, read out of its file. Nothing if the file is missing or is not it.
function Get-LoaderVersion {
    param([string]$Dll)
    if (-not (Test-Path -LiteralPath $Dll)) { return $null }
    $text = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes($Dll))
    $found = [regex]::Match($text, 'W2R Mod Loader host (\d+\.\d+\.\d+)')
    if ($found.Success) { return [version]$found.Groups[1].Value }
    return $null
}

# Brings the copy's Mod Loader up to the installed game's, if it is older. Says what it did.
function Update-CopyLoader {
    param([string]$From, [string]$Into)
    $source = Join-Path $From 'version.dll'
    $target = Join-Path $Into 'version.dll'
    $new = Get-LoaderVersion $source
    if ($null -eq $new) { return "Mod Loader: none found in $From. The test copy's was left as it is." }
    $had = Test-Path -LiteralPath $target
    $old = Get-LoaderVersion $target
    if ($had -and $null -eq $old) { return "Mod Loader: the test copy's version.dll is not a Mod Loader this script can read. Left as it is." }
    if ($had -and $old -ge $new) { return "Mod Loader: the test copy has $old, the installed game has $new. Nothing to copy." }
    $kept = ''
    if ($had) {
        $backup = "$target.$(Get-Date -Format 'yyyyMMdd-HHmmss').bak"
        Copy-Item -LiteralPath $target -Destination $backup -ErrorAction Stop
        $kept = " The old file is kept as $(Split-Path $backup -Leaf)."
    }
    Copy-Item -LiteralPath $source -Destination $target -Force -ErrorAction Stop
    if ((Get-FileHash -LiteralPath $target).Hash -ne (Get-FileHash -LiteralPath $source).Hash) {
        return "Mod Loader: the copied file does not match the installed game's. Check $target."
    }
    if ($had) { return "Mod Loader: the test copy was brought from $old to $new.$kept" }
    return "Mod Loader: the test copy had none and now has $new."
}

# Tells the Mod Loader app which x86 folder to look in. Says what it did.
function Set-LoaderGameFolder {
    param([string]$Root, [string]$Target, [string[]]$Known)
    $file = Join-Path $Root 'cache\game_dir.txt'
    if (-not (Test-Path -LiteralPath $file)) { return 'Mod Loader app: it remembers no game folder yet. Nothing changed.' }
    $now = ([IO.File]::ReadAllText($file)).Trim()
    if ($now -ieq $Target) { return "Mod Loader app: already looks for the game in $Target" }
    if (-not ($Known | Where-Object { $_ -ieq $now })) { return "Mod Loader app: it remembers another folder ($now). Left as it is." }
    [IO.File]::WriteAllText($file, $Target, (New-Object Text.UTF8Encoding $false))
    return "Mod Loader app: now looks for the game in $Target"
}

# ---------------------------------------------------------------- the list of pictures read ahead

# The kept list's name for a game ('stock' or 'copy').
function Get-KeptListName {
    param([string]$Game)
    if ($Game -eq 'copy') { return 'load-order.test-copy.txt' }
    return 'load-order.main.txt'
}

# Whose pictures a list names, by the game folders' own names: 'stock', 'copy', 'both', or
# 'neither' (paths through the link, a plugin's own files, or an empty list). Each line is a
# number, a tab and a full path.
function Get-ListGame {
    param([string]$File, [string]$Install, [string]$Copy)
    $stock = $false
    $copied = $false
    foreach ($line in [IO.File]::ReadAllLines($File)) {
        $path = @($line -split "`t")[-1].Trim()
        if ($path.StartsWith($Install.TrimEnd('\') + '\', [StringComparison]::OrdinalIgnoreCase)) { $stock = $true }
        if ($path.StartsWith($Copy.TrimEnd('\') + '\', [StringComparison]::OrdinalIgnoreCase)) { $copied = $true }
    }
    if ($stock -and $copied) { return 'both' }
    if ($stock) { return 'stock' }
    if ($copied) { return 'copy' }
    return 'neither'
}

# Gives the game being switched to its own list of pictures to read ahead, and puts the one in
# use away under the game it belongs to. $From is the game in use before the switch ('stock',
# 'copy', or nothing where that could not be told). Says what it did.
#
# Whose list it is: what its paths say comes first. A list that names neither game folder
# (paths through the link) is taken for the game that was in use. A list nobody can place is
# set aside as load-order.set-aside.txt, never deleted, and the loader starts a new one.
function Switch-ReadAheadList {
    param([string]$Root, [string]$From, [string]$To, [string]$Install, [string]$Copy)
    $cache = Join-Path $Root 'cache'
    if (-not (Test-Path -LiteralPath $cache -PathType Container)) { return 'Read-ahead list: the Mod Loader has no cache folder yet. Nothing changed.' }
    $inUse = Join-Path $cache 'load-order.txt'
    $names = @{ stock = 'Main'; copy = 'Test copy' }
    $did = @()
    if (Test-Path -LiteralPath $inUse) {
        $owner = Get-ListGame $inUse $Install $Copy
        if ($owner -eq 'neither') { $owner = $From }
        if ($owner -eq $To) { return "Read-ahead list: the one in use is $($names[$To])'s already. Left as it is." }
        if ($owner -in @('stock', 'copy')) {
            $kept = Join-Path $cache (Get-KeptListName $owner)
            Move-Item -LiteralPath $inUse -Destination $kept -Force -ErrorAction Stop
            $did += "$($names[$owner])'s was put away as $(Split-Path $kept -Leaf)"
        } else {
            $aside = Join-Path $cache 'load-order.set-aside.txt'
            Move-Item -LiteralPath $inUse -Destination $aside -Force -ErrorAction Stop
            $did += "the one in use could not be placed and was set aside as $(Split-Path $aside -Leaf)"
        }
    }
    $mine = Join-Path $cache (Get-KeptListName $To)
    if (Test-Path -LiteralPath $mine) {
        $other = 'stock'
        if ($To -eq 'stock') { $other = 'copy' }
        if ((Get-ListGame $mine $Install $Copy) -in @($other, 'both')) {
            $did += "$(Split-Path $mine -Leaf) names the other game's files and was left where it is"
        } else {
            Move-Item -LiteralPath $mine -Destination $inUse -ErrorAction Stop
            $did += "$($names[$To])'s was put back"
        }
    } else {
        $did += "$($names[$To]) has none kept, so the loader starts a new one (the first map loads about half a second slower)"
    }
    return 'Read-ahead list: ' + ($did -join '; ') + '.'
}

# One line for the status view: whose list is in use and which are kept.
function Get-ReadAheadState {
    param([string]$Root, [string]$Active, [string]$Install, [string]$Copy)
    $cache = Join-Path $Root 'cache'
    $inUse = Join-Path $cache 'load-order.txt'
    $names = @{ stock = "Main's files"; copy = "the Test copy's files"; both = "both games' files"; neither = 'no game folder (paths through the link, or none)' }
    $kept = @('stock', 'copy' | Where-Object { Test-Path -LiteralPath (Join-Path $cache (Get-KeptListName $_)) } | ForEach-Object { Get-KeptListName $_ })
    $tail = ''
    if ($kept.Count -gt 0) { $tail = "   (kept: $($kept -join ', '))" }
    if (-not (Test-Path -LiteralPath $inUse)) { return "  Read-ahead list in use: none, the loader starts a new one$tail" }
    $owner = Get-ListGame $inUse $Install $Copy
    $line = "  Read-ahead list in use: names $($names[$owner])$tail"
    $wrong = ($owner -eq 'both') -or ($owner -in @('stock', 'copy') -and $Active -in @('stock', 'copy') -and $owner -ne $Active)
    if ($wrong) { $line += "`n    That is not the game in use: memory fills with every map loaded. Run the switch to this game again to put it right." }
    return $line
}

# ---------------------------------------------------------------- the Warcraft I Port plugin

# Whether a plugin is switched on in the Mod Loader's settings: $true, $false, or nothing where
# it is not installed or the settings cannot be read.
function Get-PluginOn {
    param([string]$Root, [string]$Id)
    $file = Join-Path $Root 'config\state.json'
    if (-not (Test-Path -LiteralPath $file)) { return $null }
    try { $state = [IO.File]::ReadAllText($file) | ConvertFrom-Json } catch { return $null }
    if ($null -eq $state.plugins) { return $null }
    $entry = $state.plugins.PSObject.Properties[$Id]
    if ($null -eq $entry) { return $null }
    return [bool]$entry.Value.enabled
}

# Switches a plugin on or off with the Mod Loader app's own command. Says what it did.
function Set-PluginOn {
    param([string]$Loader, [string]$Root, [string]$Id, [bool]$On)
    $word = 'off'
    if ($On) { $word = 'on' }
    $now = Get-PluginOn $Root $Id
    if ($null -eq $now) { return "Plugin ${Id}: not installed, or the Mod Loader's settings could not be read. Nothing changed." }
    if ($now -eq $On) { return "Plugin ${Id}: already $word." }
    if (-not (Test-Path -LiteralPath $Loader)) { return "Plugin ${Id}: NOT switched $word, the Mod Loader app was not found at $Loader" }
    $command = 'disable'
    if ($On) { $command = 'enable' }
    $said = (& $Loader --root $Root $command $Id 2>&1 | Out-String).Trim()
    if ((Get-PluginOn $Root $Id) -ne $On) { return "Plugin ${Id}: NOT switched $word. The Mod Loader app said: $said" }
    return "Plugin ${Id}: switched $word."
}

# ---------------------------------------------------------------- Battle.net accounts

# The accounts Battle.net has saved, in its order. The first is the one it signs in with.
function Get-SavedAccounts {
    param([string]$Config)
    if (-not (Test-Path -LiteralPath $Config)) { return @() }
    $found = [regex]::Match([IO.File]::ReadAllText($Config), '"SavedAccountNames"\s*:\s*"([^"]*)"')
    if (-not $found.Success) { return @() }
    return @($found.Groups[1].Value.Split(',') | ForEach-Object { $_.Trim() } | Where-Object { $_ })
}

# An account name with its middle hidden, for lines that may be read by somebody else.
function Hide-Name {
    param([string]$Name)
    $at = $Name.IndexOf('@')
    if ($at -lt 0) { $at = $Name.Length }
    $shown = [Math]::Min(2, $at)
    return $Name.Substring(0, $shown) + '***' + $Name.Substring($at)
}

# Moves one saved account to the front of Battle.net's list. Only that one value in the file is
# rewritten; the file as it was is kept beside it. Says what it did.
function Set-FirstAccount {
    param([string]$Config, [string]$Name)
    $names = @(Get-SavedAccounts $Config)
    $picked = @($names | Where-Object { $_ -ieq $Name })
    if ($picked.Count -eq 0) {
        return 'Battle.net account: the one picked is no longer among the accounts Battle.net has saved. Left as it is. Pick again with -To accounts.'
    }
    if ($names[0] -ieq $Name) { return "Battle.net account: $(Hide-Name $Name) is already the first." }
    $order = (@($picked[0]) + @($names | Where-Object { $_ -ine $Name })) -join ','
    $bytes = [IO.File]::ReadAllBytes($Config)
    $marked = $bytes.Length -ge 3 -and $bytes[0] -eq 0xEF -and $bytes[1] -eq 0xBB -and $bytes[2] -eq 0xBF
    $utf8 = New-Object Text.UTF8Encoding $false
    $start = 0
    if ($marked) { $start = 3 }
    $text = $utf8.GetString($bytes, $start, $bytes.Length - $start)
    $value = New-Object regex '("SavedAccountNames"\s*:\s*")[^"]*(")'
    $text = $value.Replace($text, { param($m) $m.Groups[1].Value + $order + $m.Groups[2].Value }, 1)
    Copy-Item -LiteralPath $Config -Destination "$Config.before-switch" -Force -ErrorAction Stop
    $out = $utf8.GetBytes($text)
    if ($marked) { $out = [byte[]](@(0xEF, 0xBB, 0xBF) + $out) }
    [IO.File]::WriteAllBytes($Config, $out)
    return "Battle.net account: $(Hide-Name $Name) is now the first of $($names.Count), so Battle.net signs in with it."
}

# The picks: which account goes with which game. Nothing if they were never asked for.
function Read-Picks {
    param([string]$Picks)
    if (-not (Test-Path -LiteralPath $Picks)) { return $null }
    $got = @{ copy = ''; stock = '' }
    foreach ($line in [IO.File]::ReadAllLines($Picks)) {
        $at = $line.IndexOf('=')
        if ($at -lt 1) { continue }
        $key = $line.Substring(0, $at).Trim()
        if ($got.ContainsKey($key)) { $got[$key] = $line.Substring($at + 1).Trim() }
    }
    return $got
}

function Save-Picks {
    param([string]$Picks, [string]$ForCopy, [string]$ForStock)
    $folder = Split-Path $Picks
    if (-not (Test-Path -LiteralPath $folder)) { New-Item -ItemType Directory -Force $folder | Out-Null }
    [IO.File]::WriteAllLines($Picks, [string[]]@("copy=$ForCopy", "stock=$ForStock"), (New-Object Text.UTF8Encoding $false))
}

# Asks which saved account goes with which game, and keeps the answer.
function Request-Picks {
    param([string]$Config, [string]$Picks)
    $names = @(Get-SavedAccounts $Config)
    if ($names.Count -lt 2) {
        Write-Host "Battle.net has $($names.Count) saved account(s), so there is nothing to pick between. Accounts are left alone."
        return
    }
    Write-Host ''
    Write-Host 'The accounts Battle.net has saved:'
    for ($i = 0; $i -lt $names.Count; $i++) { Write-Host "  $($i + 1). $($names[$i])" }
    Write-Host 'Give a number, or just press Enter to leave the accounts alone.'
    $chosen = @('', '')
    $asks = @('Which account goes with Test copy?', 'Which account goes with Main (the installed game)?')
    for ($q = 0; $q -lt 2; $q++) {
        $answer = (Read-Host $asks[$q]).Trim()
        $number = 0
        if (-not [int]::TryParse($answer, [ref]$number) -or $number -lt 1 -or $number -gt $names.Count) {
            Save-Picks $Picks '' ''
            Write-Host 'Accounts are left alone. To pick later, run this with -To accounts.'
            return
        }
        $chosen[$q] = $names[$number - 1]
    }
    Save-Picks $Picks $chosen[0] $chosen[1]
    Write-Host "Kept in $Picks"
}

# ---------------------------------------------------------------- what the user is shown

function Show-State {
    param([string]$Install, [string]$Parked, [string]$Copy, [string]$CopyAside, [string]$Link, [string]$Root, [string]$AgentDb, [string]$Picks)
    $stockAt = $Install
    if (-not (Test-Path -LiteralPath $Install)) { $stockAt = $Parked }
    $record = Get-BattleNetFolder $AgentDb @($Link, $Copy, $Install, $Parked)
    $setUp = Test-SamePath $record $Link
    $active = Get-ActiveGame $Install $Parked $Copy $Link $AgentDb
    switch ($active) {
        'stock' { Write-Host 'In use now: Main (the installed game).' -ForegroundColor Cyan }
        'copy' { Write-Host 'In use now: Test copy.' -ForegroundColor Cyan }
        default { Write-Host 'In use now: this script cannot tell.' -ForegroundColor Yellow }
    }
    switch (Get-Layout $Install $Parked $Copy $Link) {
        'elsewhere' { Write-Host 'The folder link points at neither game.' -ForegroundColor Yellow }
        'blocked' { Write-Host "A real folder sits where the link belongs: $Link" -ForegroundColor Yellow }
        'both' { Write-Host 'The installed game is parked, and there is a game folder in its place again.' -ForegroundColor Yellow }
        'none' { Write-Host 'No installed game found, parked or not.' -ForegroundColor Yellow }
        'copy-old' { Write-Host '  The installed game is parked, from the older way of switching.' }
    }
    if (-not $setUp) { Write-Host '  The folder link is not set up yet: the next switch does that, with one last "Locate the game".' }
    $stock = Get-LoaderVersion (Join-Path $stockAt 'x86\version.dll')
    $copied = Get-LoaderVersion (Join-Path $Copy 'x86\version.dll')
    if ($null -eq $stock) { $stock = 'none' }
    if ($null -eq $copied) { $copied = 'none' }
    Write-Host "  Installed game: $stockAt   (Mod Loader $stock)"
    Write-Host "  Test copy:      $Copy   (Mod Loader $copied)"
    if ((-not (Test-Path -LiteralPath $Copy)) -and (Test-Path -LiteralPath $CopyAside)) {
        Write-Host "  The test copy is still set aside as: $CopyAside   (the next switch puts it back)" -ForegroundColor Yellow
    }
    $target = Get-LinkTarget $Link
    if ($target) { Write-Host "  Folder link:    $Link  ->  $target" } else { Write-Host "  Folder link:    $Link   (not made yet)" }
    if ($record) { Write-Host "  Battle.net starts the game in: $record" } else { Write-Host '  Battle.net starts the game in: (could not be told)' }
    $file = Join-Path $Root 'cache\game_dir.txt'
    if (Test-Path -LiteralPath $file) {
        Write-Host "  The Mod Loader app looks for the game in: $(([IO.File]::ReadAllText($file)).Trim())"
    }
    if (Test-Path -LiteralPath (Join-Path $Root 'cache') -PathType Container) {
        try { Write-Host (Get-ReadAheadState $Root $active $Install $Copy) } catch { Write-Host "  Read-ahead list: could not be read: $($_.Exception.Message)" }
    }
    $on = Get-PluginOn $Root $PortPlugin
    if ($null -ne $on) {
        $word = 'off'
        if ($on) { $word = 'on' }
        $line = "  Warcraft I Port plugin: $word"
        if (($active -eq 'stock' -and $on) -or ($active -eq 'copy' -and -not $on)) { $line += '   (meant to be off in Main and on in the test copy: the next switch puts it right)' }
        Write-Host $line
    }
    $picked = Read-Picks $Picks
    if ($null -eq $picked) { Write-Host '  Battle.net accounts: not picked yet.' }
    elseif ($picked.copy -and $picked.stock) { Write-Host '  Battle.net accounts: one is picked for each game.' }
    else { Write-Host '  Battle.net accounts: left alone.' }
}

# ---------------------------------------------------------------- running programs

# Closes Battle.net and its helper. True when neither is left.
function Stop-BattleNet {
    $apps = @(Get-Process | Where-Object { $_.ProcessName -eq 'Battle.net' })
    $apps | ForEach-Object {
        Write-Host "Closing $($_.ProcessName) ($($_.Id))"
        Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue
    }
    # The helper is given a moment to finish what it is writing before it is closed too.
    if ($apps.Count -gt 0) { Start-Sleep -Seconds 4 }
    Get-Process | Where-Object { $_.ProcessName -eq 'Agent' } | ForEach-Object {
        Write-Host "Closing $($_.ProcessName) ($($_.Id))"
        Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue
    }
    Start-Sleep -Seconds 3
    return -not (Get-Process | Where-Object { $_.ProcessName -in @('Battle.net', 'Agent') })
}

# Windows will not rename a folder while a program is running from inside it. The Mod Loader, its
# toolkit (x86\Mods\W2Toolkit) and PUDForge all live in the game folder. False if the user said no.
function Close-ProgramsIn {
    param([string]$Folder)
    $inside = @(Get-CimInstance Win32_Process | Where-Object { $_.ExecutablePath -and $_.ExecutablePath.StartsWith($Folder + '\', [StringComparison]::OrdinalIgnoreCase) })
    if ($inside.Count -eq 0) { return $true }
    Write-Host 'These programs are running from inside the game folder and have to be closed first:' -ForegroundColor Yellow
    $inside | ForEach-Object { Write-Host "  $($_.Name)  ($($_.ExecutablePath))" }
    if ((Read-Host 'Close them now? (y/n)') -ne 'y') { return $false }
    $inside | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
    Start-Sleep -Seconds 2
    return $true
}

# Starts Battle.net the way a double-click would, so that it does not get this window's
# administrator rights (the game must not run as administrator).
function Start-BattleNet {
    param([string]$App)
    if (-not (Test-Path -LiteralPath $App)) { return $false }
    try { Start-Process explorer.exe -ArgumentList "`"$App`"" -ErrorAction Stop } catch { return $false }
    return $true
}

function Move-Folder {
    param([string]$From, [string]$Into)
    try {
        Rename-Item -LiteralPath $From -NewName (Split-Path $Into -Leaf) -ErrorAction Stop
        return $true
    } catch {
        Write-Host "Windows refused to rename $From : $($_.Exception.Message)" -ForegroundColor Red
        Write-Host 'Something still has it open. Close any File Explorer window showing it and any program started from it, then run this again.'
        return $false
    }
}

# Loaded with a dot (". battlenet-switch.ps1") this file only gives its functions, for testing.
if ($MyInvocation.InvocationName -eq '.') { return }

# ---------------------------------------------------------------- the run

if ($To -eq 'status') {
    Show-State $Install $Parked $Copy $CopyAside $Link $Root $AgentDb $Picks
    return
}

if ($To -eq 'accounts') {
    Request-Picks $BnetConfig $Picks
    return
}

$layout = Get-Layout $Install $Parked $Copy $Link
if ($To -eq 'other') {
    Show-State $Install $Parked $Copy $CopyAside $Link $Root $AgentDb $Picks
    Write-Host ''
    $active = Get-ActiveGame $Install $Parked $Copy $Link $AgentDb
    if ($active -eq 'stock') { $To = 'copy' }
    elseif ($active -eq 'copy') { $To = 'stock' }
    elseif ($layout -notin @('both', 'blocked', 'none')) {
        Write-Host 'This script cannot tell which game to switch to. Say it: run this with -To copy or -To stock. Nothing changed.' -ForegroundColor Yellow
        return
    }
}
if ($layout -eq 'both') {
    Write-Host 'Both folders are there, so this script cannot tell which is the installed game. Nothing changed.' -ForegroundColor Yellow
    Write-Host 'Look at these two and remove or rename the one that should not be there:'
    Write-Host "  $Install"
    Write-Host "  $Parked"
    return
}
if ($layout -eq 'blocked') {
    Write-Host "A real folder sits where the link belongs. Move it away or name another place with -Link. Nothing changed." -ForegroundColor Yellow
    Write-Host "  $Link"
    return
}
if ($layout -eq 'none') {
    Write-Host 'No installed game found. Nothing changed.' -ForegroundColor Yellow
    return
}

$name = 'Main'
if ($To -eq 'copy') { $name = 'Test copy' }
if (-not $Yes) {
    # The braces matter: without them PowerShell reads "name?" as the variable's name.
    if ((Read-Host "Switch Battle.net to ${name}? (y/n)") -ne 'y') {
        Write-Host 'Nothing changed.'
        return
    }
    if ($null -eq (Read-Picks $Picks)) { Request-Picks $BnetConfig $Picks }
}

# The run itself sits in a block, so that every way out of it (each "return" below) comes to the
# question at the very end.
$script:HandedOver = $false
$global:W2RSwitchHandedOver = $false
. {
    $candidates = @($Link, $Copy, $Install, $Parked)
    $record = Get-BattleNetFolder $AgentDb $candidates
    # The game in use before anything is changed: the read-ahead list in use is taken for its own.
    $before = Get-ActiveGame $Install $Parked $Copy $Link $AgentDb
    if ($before -notin @('stock', 'copy')) { $before = '' }
    $unpark = (Test-Path -LiteralPath $Parked) -and -not (Test-Path -LiteralPath $Install)
    $locate = -not (Test-SamePath $record $Link)
    # Which folder has to be gone for a minute so that Battle.net offers "Locate the game".
    $hide = $null
    if ($locate -and (Test-SamePath $record $Copy)) { $hide = $Copy; $aside = $CopyAside; $show = $Install }
    if ($locate -and (Test-SamePath $record $Install)) { $hide = $Install; $aside = $Parked; $show = $Copy }

    $identity = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
    $admin = $identity.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    # Called when a step needs administrator rights: the same run starts again in a window that has them.
    function Request-Admin {
        param([string]$Why)
        Write-Host "$Why Asking Windows for administrator rights..."
        $arguments = @('-NoExit', '-ExecutionPolicy', 'Bypass', '-File', "`"$PSCommandPath`"", '-To', $To, '-Yes',
            '-Install', "`"$Install`"", '-Copy', "`"$Copy`"", '-Link', "`"$Link`"", '-Root', "`"$Root`"",
            '-BnetConfig', "`"$BnetConfig`"", '-BnetApp', "`"$BnetApp`"", '-AgentDb', "`"$AgentDb`"", '-Picks', "`"$Picks`"",
            '-Loader', "`"$Loader`"")
        try {
            Start-Process powershell -Verb RunAs -ArgumentList $arguments -ErrorAction Stop
        } catch {
            Write-Host 'Windows did not give administrator rights. Nothing more was changed.' -ForegroundColor Yellow
            return
        }
        Write-Host 'The rest happens in the new window.'
        $script:HandedOver = $true
        $global:W2RSwitchHandedOver = $true
        if ($FromCmd) { exit 3 }
    }

    if (-not $Trial -and -not $admin -and ($unpark -or (Test-SamePath $hide $Install))) {
        Request-Admin 'The installed game folder in Program Files has to be renamed.'
        return
    }

    if (-not $Trial) {
        if (Get-Process | Where-Object { $_.ProcessName -like 'Warcraft*' }) {
            Write-Host 'Warcraft is running. Close it first, then run this again.' -ForegroundColor Yellow
            return
        }
        if ($unpark -and -not (Close-ProgramsIn $Parked)) { Write-Host 'Nothing changed. Close them yourself, then run this again.'; return }
        if ($hide -and -not (Close-ProgramsIn $hide)) { Write-Host 'Nothing changed. Close them yourself, then run this again.'; return }
        if (-not (Stop-BattleNet)) {
            if ($admin) {
                Write-Host 'Battle.net or its helper would not close. Close Battle.net yourself (also from the tray by the clock), then run this again.' -ForegroundColor Yellow
            } else {
                Request-Admin 'Battle.net or its helper would not close.'
            }
            return
        }
    }

    # A test copy left set aside by a first run that was not finished.
    if ((-not (Test-Path -LiteralPath $Copy)) -and (Test-Path -LiteralPath $CopyAside)) {
        if (-not (Move-Folder $CopyAside $Copy)) { return }
        Write-Host "Put the test copy back: $Copy" -ForegroundColor Green
    }

    if ($unpark) {
        if (-not (Move-Folder $Parked $Install)) { Write-Host 'Nothing was changed.'; return }
        Write-Host "Gave the installed game its own name back: $Install" -ForegroundColor Green
    }

    $target = $Install
    if ($To -eq 'copy') { $target = $Copy }
    if (-not (Test-Path -LiteralPath (Join-Path $target 'x86\Warcraft II.exe'))) {
        Write-Host "No game found in $target : nothing more done." -ForegroundColor Yellow
        return
    }

    if ($locate -and $hide) {
        # The one time "Locate the game" is needed: Battle.net is taught the link's address.
        if (-not (Move-Folder $hide $aside)) { Write-Host 'The link was not set up. Nothing else was changed.'; return }
        try {
            Set-Link $Link $show
        } catch {
            Write-Host "The link could not be made: $($_.Exception.Message)" -ForegroundColor Red
            [void](Move-Folder $aside $hide)
            return
        }
        Write-Host ''
        Write-Host 'One time only, Battle.net has to be shown the new place.' -ForegroundColor Cyan
        if ($Trial -or -not (Start-BattleNet $BnetApp)) { Write-Host '  0. Start Battle.net from the Start menu (not from this window).' }
        else { Write-Host '  Battle.net is starting.' }
        Write-Host '  1. Open the Warcraft II: Remastered page.'
        Write-Host '  2. Do NOT press Install. Use "Locate the game" (small link by the Install button).'
        Write-Host "  3. Choose this folder: $Link"
        Write-Host '  4. Wait until Battle.net shows Play. Do NOT press Play.'
        Write-Host '  5. Come back to this window.'
        [void](Read-Host 'Press Enter here when Battle.net shows Play')
        $took = $false
        for ($i = 0; $i -lt 10 -and -not $took; $i++) {
            $took = Test-SamePath (Get-BattleNetFolder $AgentDb $candidates) $Link
            if (-not $took) { Start-Sleep -Seconds 2 }
        }
        if (-not $took) {
            Write-Host 'Battle.net has not written the new place down yet, as far as this script can read.' -ForegroundColor Yellow
            $took = (Read-Host 'Does Battle.net show Play for Warcraft II: Remastered now? (y/n)') -eq 'y'
        }
        if (-not $Trial -and -not (Stop-BattleNet)) {
            Write-Host 'Battle.net or its helper would not close. Close Battle.net yourself (also from the tray by the clock).' -ForegroundColor Yellow
            [void](Read-Host 'Press Enter here when it is closed')
        }
        if (-not (Move-Folder $aside $hide)) {
            Write-Host "IMPORTANT: this folder still has its set-aside name: $aside" -ForegroundColor Red
            Write-Host "Rename it back to: $(Split-Path $hide -Leaf)   (or run this again, which does it)"
            return
        }
        Write-Host "Put back: $hide" -ForegroundColor Green
        if (-not $took) {
            Write-Host 'The link was not taken by Battle.net, so Battle.net still starts the game it started before. Run this again to retry.' -ForegroundColor Yellow
            return
        }
    } elseif ($locate) {
        Write-Host 'This script could not read where Battle.net thinks the game is.' -ForegroundColor Yellow
        Write-Host "If Battle.net shows Install, use `"Locate the game`" and choose: $Link"
        Write-Host 'If it shows Play and starts the wrong game, tell that to whoever looks after this script.'
    }

    try {
        Set-Link $Link $target
    } catch {
        Write-Host "The link could not be pointed at $name : $($_.Exception.Message)" -ForegroundColor Red
        return
    }
    Write-Host "Battle.net's folder now leads to $name : $Link  ->  $target" -ForegroundColor Green

    if ($To -eq 'copy') {
        try {
            Write-Host (Update-CopyLoader (Join-Path $Install 'x86') (Join-Path $Copy 'x86'))
        } catch {
            Write-Host "Mod Loader: could not bring the test copy up to date: $($_.Exception.Message)" -ForegroundColor Yellow
        }
    }
    try {
        Write-Host (Set-LoaderGameFolder $Root (Join-Path $Link 'x86') @((Join-Path $Install 'x86'), (Join-Path $Copy 'x86'), (Join-Path $Link 'x86')))
    } catch {
        Write-Host "Mod Loader app: could not be told where the game is: $($_.Exception.Message)" -ForegroundColor Yellow
    }
    try {
        Write-Host (Switch-ReadAheadList $Root $before $To $Install $Copy)
    } catch {
        Write-Host "Read-ahead list: could not be changed: $($_.Exception.Message)" -ForegroundColor Yellow
        Write-Host '  If the game freezes or shows a texture error after a few maps, close it and start it again.'
    }
    try {
        $said = Set-PluginOn $Loader $Root $PortPlugin ($To -eq 'copy')
        if ($said -like '*NOT switched*') { Write-Host $said -ForegroundColor Yellow } else { Write-Host $said }
    } catch {
        Write-Host "Plugin ${PortPlugin}: could not be switched: $($_.Exception.Message)" -ForegroundColor Yellow
    }

    $picked = Read-Picks $Picks
    if ($null -ne $picked -and $picked[$To]) {
        try {
            Write-Host (Set-FirstAccount $BnetConfig $picked[$To])
        } catch {
            Write-Host "Battle.net account: could not be changed: $($_.Exception.Message)" -ForegroundColor Yellow
        }
    } else {
        Write-Host 'Battle.net account: left alone.'
    }

    Write-Host ''
    if (-not $Trial -and (Start-BattleNet $BnetApp)) {
        Write-Host "Done. Battle.net is starting: press Play there, and it starts $name." -ForegroundColor Green
    } else {
        Write-Host "Done. Start Battle.net from the Start menu and press Play: it starts $name." -ForegroundColor Green
    }
    Write-Host 'If Battle.net asks to sign in, the picked account is no longer remembered: sign in there yourself.'
}

# The work went on in another window: this one has nothing more to say.
if ($script:HandedOver) { return }

# The last word is the user's. On "y" the window closes. On anything else the switch starts over
# from the top in this same window: it says which game is in use and asks again.
while ($true) {
    Write-Host ''
    $answer = Read-Host 'Are you done and want to exit? (y/n)'
    if ($answer -eq 'y') { break }
    # With nobody at the keyboard (answers fed from a file), running out of answers ends it.
    if ([Console]::IsInputRedirected -and -not $answer) { break }
    Write-Host ''
    Write-Host '---------------------------------------------------------------- again'
    $again = @{ To = 'other'; Install = $Install; Copy = $Copy; Link = $Link; Root = $Root; BnetConfig = $BnetConfig
        BnetApp = $BnetApp; AgentDb = $AgentDb; Picks = $Picks; Loader = $Loader; FromCmd = $FromCmd; Trial = $Trial }
    & $PSCommandPath @again
    # That run closes the window itself on "y". It comes back here if it stopped before its own
    # question (a "n" to the switch, or nothing to switch), or if its work moved to a new window.
    if ($global:W2RSwitchHandedOver) {
        if ($FromCmd) { [Environment]::Exit(3) }
        return
    }
}
if ($Trial) { return }
# Closes the window. switch-game.cmd takes 3 as "do not wait for a key".
if ($FromCmd) { [Environment]::Exit(3) }
[Environment]::Exit(0)
