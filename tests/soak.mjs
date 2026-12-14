// Read-only oracle for the Omega-generated browser client. No server or clock needed.
import { strict as assert } from 'node:assert';
import { readFileSync } from 'node:fs';
import { runInNewContext } from 'node:vm';
import test from 'node:test';

const js = readFileSync(process.argv[2] || new URL('../public/js/omega-soak.js', import.meta.url), 'utf8');
const reading = {
  status:'RUNNING', mode:'NOMINAL', temp_c:50.5, ticks:48, elapsed_hours:4, target_hours:72,
  progress_pct:5.56, nvidia_mods:0, xid_delta:0, alerts_emitted:0, down_nodes:'0/6',
  merkle_root:'1'.repeat(64), last_tick_utc:'2026-12-10T13:02:12Z'
};
async function preview(age, sample = reading) {
  let time = Date.parse(reading.last_tick_utc) + age;
  const callbacks = {}, warnings = [], events = [], queue = new Map();
  const strip = {dataset:{}, dispatchEvent:ev=>events.push(ev.type)};
  const status = {}, detail = {};
  const elements = {'soak-live-strip':strip, 'soak-status':status, 'soak-detail':detail};
  class Clock extends Date { static now() { return time; } }
  const window = {addEventListener:(event,f)=>{callbacks[event]=f;}};
  const document = {...window, getElementById:id=>elements[id]};
  runInNewContext(js, {
    window, document, location:{protocol:'https:'}, Date:Clock, AbortController,
    CustomEvent:class { constructor(type){this.type=type;} },
    console:{warn:value=>warnings.push(value)},
    setTimeout(fn,ms){queue.set(fn,ms);return fn;},
    clearTimeout:fn=>queue.delete(fn),
    fetch:async (url,options)=>{
      assert.equal(url,'/live-soak.json');
      assert.equal(options.cache,'no-store');
      assert.equal(options.credentials,'omit');
      return {ok:!!sample, json:async()=>sample};
    }
  });
  await new Promise(resolve=>setImmediate(resolve));
  return {strip,status,detail,warnings,events,
    advance(ms){time+=ms;for(const [fn,delay] of Array.from(queue))if(delay<=ms)fn();},
    async refresh(newSample){sample=newSample;await callbacks.online();}
  };
}

test('at 15 minutes the next millisecond expires the display even without a poll',async()=>{
  const view=await preview(900000);
  assert.equal(view.status.textContent,'Live');
  assert.equal(view.detail.textContent,'50.5°C · 0 XID');
  view.advance(1);
  assert.equal(view.status.textContent,'Snapshot');
  assert.deepEqual(view.events,['aien-onchange']);
  assert.match(view.warnings[0],/aien-onchange/);
  await view.refresh(null);
  assert.equal(view.status.textContent,'Snapshot');
  assert.equal(view.warnings.length,1);
  await view.refresh({...reading,last_tick_utc:'2026-12-10T13:17:12Z'});
  assert.equal(view.status.textContent,'Live');
  await view.refresh(reading);
  assert.equal(view.status.textContent,'Live');
});

test('missing, malformed, future and non-nominal readings stay out of live mode',async()=>{
  for(const bad of [null,{}, {last_tick_utc:'bogus'}, {last_tick_utc:['2026-12-10T13:02:12Z']},
    {last_tick_utc:'2026-12-10T13:03:12Z'}, {last_tick_utc:'2026-02-30T13:02:12Z'},
    {down_nodes:'1/6'}, {nvidia_mods:1}, {status:'STOPPED'}, {alerts_emitted:1}, {xid_delta:1},
    {mode:'PAUSED'}, {merkle_root:'unavailable'}, {temp_c:null}, {temp_c:'49.8'}]) {
    const v=await preview(0,bad===null?null:Object.keys(bad).length?{...reading,...bad}:bad);
    assert.equal(v.strip.dataset.state,'snapshot');
    assert.notEqual(v.status.textContent,'Live');
  }
  const stale=await preview(259200000);
  assert.equal(stale.status.textContent,'Snapshot');
  assert.equal(stale.detail.textContent,'Last sync 3 d ago');
});
