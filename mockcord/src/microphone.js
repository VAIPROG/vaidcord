// One 20 ms frame per post. The audio context resamples the device to 48 kHz.
class Capture extends AudioWorkletProcessor {
  constructor(){
    super()
    this.samples=new Int16Array(960)
    this.offset=0
  }
  process(inputs){
    for(const sample of inputs[0]?.[0]||[]){
      this.samples[this.offset++]=Math.round(Math.min(1,Math.max(-1,sample))*32767)
      if(this.offset===960){
        this.port.postMessage(this.samples.buffer,[this.samples.buffer])
        this.samples=new Int16Array(960)
        this.offset=0
      }
    }
    return true
  }
}
registerProcessor('pcm-capture',Capture)
