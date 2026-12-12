"""Build the standalone review page from the measured diagnostics."""
import csv
import json
from pathlib import Path

data = {}
for file in sorted(Path("results").glob("*.tsv")):
    groups = {}
    for kind, path, line, item, message in csv.reader(file.open(), delimiter="\t"):
        group = groups.setdefault(kind, {"count": 0, "examples": []})
        group["count"] += 1
        if item == "tech_gene_expressions" and kind == "repeated field" and len(group["examples"]) == 2:
            group["examples"].pop()
        if len(group["examples"]) < 2:
            group["examples"].append(f"{path}:{line} · {item}\n{message}")
    data[file.stem] = groups

page = """<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Rule checks on real script</title>
<style>
body{font:17px/1.5 system-ui,sans-serif;max-width:54rem;margin:3rem auto;padding:0 1rem;color:#202b2e}
fieldset{border:0;margin:1rem 0;padding:0}legend,h2{font-weight:650}label{display:inline-block;margin-right:1rem}
pre{white-space:pre-wrap;overflow-wrap:anywhere;background:#f2f5f5;padding:.7rem 1rem}
button,select{font:inherit}small{color:#475658}
</style><main>
<h1>Rule checks on real script</h1>
<p>Which messages appear when the checker changes how it reads overlapping event types or an omitted army scope?</p>
<label>Script <select id="corpus"><option value="vanilla">Stellaris 4.6.1</option><option value="mod">Gigastructural Engineering</option></select></label>
<fieldset><legend>Matching event subtypes</legend>
<label><input type="radio" name="type" value="first"> First match</label>
<label><input type="radio" name="type" value="all" checked> All matches</label></fieldset>
<fieldset><legend>Army cost trigger with an omitted FROM</legend>
<label><input type="radio" name="scope" value="clear"> Clear the slot</label>
<label><input type="radio" name="scope" value="keep" checked> Keep the declared species</label>
<label><input type="radio" name="scope" value="country"> Supply country explicitly</label></fieldset>
<section aria-live="polite" id="results"></section>
<h2>Inspect a case</h2>
<button id="event">Hidden event with two matches</button>
<button id="army">Army with a country-only trigger</button>
<button id="override">Try an explicit country slot</button>
<p id="note"></p><small>Each group shows up to two examples. Counts cover only the selected checks.</small>
</main><script>
const data=DATA;
const q=s=>document.querySelector(s);
function choose(group,value){q('input[name="'+group+'"][value="'+value+'"]').checked=true}
function display(){
 const override=q('input[name=scope]:checked').value==='country';
 if(override)choose('type','all');
 q('input[value=first]').disabled=override;
 const corpus=q('#corpus').value, type=q('input[name=type]:checked').value;
 const scope=override?'country':q('input[name=scope]:checked').value;
 const groups=data[[corpus,type,scope].join('-')];
 const root=q('#results');root.replaceChildren();
 function add(tag,txt){const el=document.createElement(tag);el.textContent=txt;root.append(el)}
 add('h2',Object.values(groups).reduce((n,g)=>n+g.count,0)+' findings');
 if(override)add('p','Local experiment with all matches and an explicit country FROM in army resources.');
 for(const [label,g] of Object.entries(groups)){add('h3',label+' · '+g.count);for(const sample of g.examples)add('pre',sample)}
 q('#note').textContent='';
}
document.querySelectorAll('input,select').forEach(el=>el.onchange=()=>display());
function preset(type,scope,note){q('#corpus').value='vanilla';choose('type',type);choose('scope',scope);display();q('#note').textContent=note}
q('#event').onclick=()=>preset('first','keep','Switch to All matches. The hidden event no longer requires a title.');
q('#army').onclick=()=>preset('all','clear','Switch to Keep the declared species. FROM now exists, but is_nomadic requires a country.');
q('#override').onclick=()=>preset('all','country','The override removes the army reports. The five technology reports remain.');
display();
</script></html>"""
Path("review.html").write_text(page.replace("=DATA;", "=" + json.dumps(data).replace("<", "\\u003c") + ";"))
