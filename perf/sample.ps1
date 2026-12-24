$first=Get-Process dota2,Tempo,node,llama-completion -ErrorAction SilentlyContinue | Select-Object Name,Id,CPU
$timer=[Diagnostics.Stopwatch]::StartNew()
Start-Sleep -Seconds 5
Get-Process dota2,Tempo,node,llama-completion -ErrorAction SilentlyContinue | ForEach-Object {$now=$_; $previous=$first | Where-Object Id -eq $now.Id; if($previous){[PSCustomObject]@{Name=$now.Name;Id=$now.Id;CorePercent=[math]::Round(100*($now.CPU-$previous.CPU)/$timer.Elapsed.TotalSeconds,1)}}}

