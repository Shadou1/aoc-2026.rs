if (($args.Count -ne 2) -and ($args.Count -ne 4)) {
    Write-Output "Usage:
    .\$($MyInvocation.MyCommand.Name) {day} {name}
    .\$($MyInvocation.MyCommand.Name) {day} {name} input {part}"

    Exit 1
}

function Get-TestInput {
    param ([int]$PartNumber)

    if (($PartNumber -ne 1) -and ($PartNumber -ne 2)) {
        Write-Output 'Only use 1 or 2 for part number'
        Exit 1
    }

    # Get test input
    $Response = Invoke-WebRequest -Uri "https://adventofcode.com/${Year}/day/${Day}" -WebSession $Session
    $TestInputs = $Response.Content | Select-String -Pattern '(?s)<pre><code>(.*?)</code></pre>' -AllMatches

    # Choose which one to use for selected part
    $Yes = [System.Management.Automation.Host.ChoiceDescription]::new('&Yes', 'Use it')
    $No = [System.Management.Automation.Host.ChoiceDescription]::new('&No', 'Dont use it')
    foreach ($TestInputMatch in $TestInputs.Matches) {
        $TestInput = $TestInputMatch.Groups[1].Value.trim()
        $Answer = $Host.UI.PromptForChoice($TestInput, "Use this test input for part ${PartNumber}?", @($Yes, $No), 0)
        if ($Answer -eq 0) {
            Set-Content -Path ".\${Folder}\input-test-part${PartNumber}.txt" -NoNewLine -Value "${TestInput}`n"
            break
        }
    }
}

# Args
$Year = '2026'
$Day = $args[0]
$DayPadded = '{0:d2}' -f $args[0]
$Name = $args[1]
$Folder = "${DayPadded}-${Name}"

# Setup Session
$Session = [Microsoft.PowerShell.Commands.WebRequestSession]::new()
$Cookie  = [System.Net.Cookie]::new('session', (Get-Content -Path ".\.session"))
$Session.Cookies.Add('https://adventofcode.com/', $Cookie)

if ($args[2] -eq 'input') {
    if (-not (Test-Path -Path $Folder)) {
        Write-Output "Download the new day first:
    .\$($MyInvocation.MyCommand.Name) ${Day} ${Name}"

        Exit 1
    }

    Get-TestInput -PartNumber $args[3]
    Exit 0
}

if (Test-Path -Path $Folder) {
    Write-Host "Folder $Folder exists! Aborting." -ForegroundColor Red
    Exit 1
}

# Duplicate 00-template folder
Copy-Item -Recurse -Path ".\00-template\" -Destination ".\${Folder}"

# Replace template with day name
(Get-Content -Path ".\${Folder}\Cargo.toml") -replace "template","${Name}" | Set-Content -Path ".\${Folder}\Cargo.toml" 
(Get-Content -Path ".\${Folder}\src\bin\part1.rs") -replace "template","${Name}" | Set-Content -Path ".\${Folder}\src\bin\part1.rs" 
(Get-Content -Path ".\${Folder}\src\bin\part2.rs") -replace "template","${Name}" | Set-Content -Path ".\${Folder}\src\bin\part2.rs" 

# Get input
try {
    $Response = Invoke-WebRequest -Uri "https://adventofcode.com/${Year}/day/${Day}/input" -WebSession $Session
    $Content = $Response.Content.trimEnd()
    Set-Content -Path ".\${Folder}\input.txt" -NoNewline -Value "${Content}`n"
} catch {
    Write-Host "Couldn't fetch input." -ForegroundColor Red
    Write-Host $_ -ForegroundColor Red
    Exit 1
}

# Choose which test input to use for part 1
Get-TestInput -PartNumber 1
