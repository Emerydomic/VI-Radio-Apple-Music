using System;
using System.IO;
using System.Drawing;
using System.Windows.Forms;
using System.Runtime.InteropServices;
using System.Diagnostics;
using System.Threading;
using System.Linq;

class Badge:Form {
 protected override bool ShowWithoutActivation {get{return true;}}
 protected override CreateParams CreateParams {get{var p=base.CreateParams;p.ExStyle|=0x080000A0;return p;}}
 public Badge(){
  FormBorderStyle=FormBorderStyle.None;ShowInTaskbar=false;TopMost=true;
  TransparencyKey=Color.Lime; BackColor=Color.FromArgb(23,23,30);
  BackgroundImage=Image.FromStream(typeof(Badge).Assembly.GetManifestResourceStream("wheel.png"));
  BackgroundImageLayout=ImageLayout.Zoom;
 }
}
class PanelRadio:Form {
 [DllImport("user32.dll")]static extern bool SetProcessDPIAware();
 [DllImport("user32.dll")]static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")]static extern int GetWindowThreadProcessId(IntPtr w,out int pid);
 [DllImport("user32.dll")]static extern bool GetClientRect(IntPtr w,out Rectangle r);
 [DllImport("user32.dll")]static extern bool ClientToScreen(IntPtr w,ref Point p);
 static readonly int[] defaults={116,221,219,220,118,33,34,0,1,2,3,4,5};
 readonly string file=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"apple_controls.json");
 int[] data=(int[])defaults.Clone();
 string[] labels={"Abrir menú","Siguiente","Anterior","Pausa / reproducir","Aleatorio","Subir volumen","Bajar volumen"};
 string[] buttons={"Círculo","Cuadrado","Triángulo","R1","Arriba","Abajo"};
 Button[] keys=new Button[7];
 ComboBox[] pads=new ComboBox[6];
 Color pink=Color.FromArgb(223,39,82);
 Label info,percent;
 TrackBar volume;
 bool saving;
 readonly System.Windows.Forms.Timer saveTimeout=new System.Windows.Forms.Timer{Interval=5000};
 System.IO.MemoryMappedFiles.MemoryMappedViewAccessor channel;
 bool loadingVolume;
 int[] original;
 int capture=-1,pid;
 bool wheel;
 Badge badge=new Badge();
 Label TextAt(string s,int x,int y,int w){
  var l=new Label{Text=s,Location=new Point(x,y),Size=new Size(w,30),TextAlign=ContentAlignment.MiddleLeft};Controls.Add(l);return l;
 }
 Button Btn(string s,int x,int y,int w){
  var b=new Button{Text=s,Location=new Point(x,y),Size=new Size(w,31),BackColor=Color.FromArgb(51,51,64),FlatStyle=FlatStyle.Flat};
  b.FlatAppearance.BorderSize=0;Controls.Add(b);return b;
 }
 void LoadData(){
  data=(int[])defaults.Clone();
  try{var v=File.ReadAllText(file).Trim().Trim('[',']').Split(',').Select(int.Parse).ToArray();
   if(v.Length==13 && v.Take(7).All(x=>x>0&&x<255)&&v.Take(7).Distinct().Count()==7&&v.Skip(7).OrderBy(x=>x).SequenceEqual(defaults.Skip(7)))data=v;
  }catch(IOException){}
  catch(FormatException){}
  catch(OverflowException){}
  original=(int[])data.Clone();
  RefreshKeys();
 }
 void RefreshKeys(){
  for(int i=0;i<7;i++){
   int v=data[i];keys[i].Text=capture==i?"Pulsa tecla…":v==5?"Ratón 4":v==6?"Ratón 5":v==219?"[":v==221?"]":v==220?"\\":v==33?"Re Pág":v==34?"Av Pág":((Keys)v).ToString();
   keys[i].BackColor=capture==i?pink:Color.FromArgb(51,51,64);
   if(i<6)pads[i].SelectedIndex=data[i+7];
  }
 }
 void Assign(int code){
  if(capture<0)return;
  if(code==27){capture=-1;RefreshKeys();return;}
  if(new[]{16,17,18,91,92,160,161,162,163,164,165}.Contains(code)||code<1||code>254)return;
  int old=Array.IndexOf(data,code,0,7);
  if(old>=0)data[old]=data[capture];
  data[capture]=code;capture=-1;RefreshKeys();info.Text="Pulsa Guardar para aplicar los cambios.";
 }
 protected override bool ProcessCmdKey(ref Message msg,Keys kd){
  int code=(int)(kd&Keys.KeyCode);
  if(capture>=0){Assign(code);return true;}
  if(code==27||code==data[0]){Dismiss();return true;}
  return base.ProcessCmdKey(ref msg,kd);
 }
 void Dismiss(){
  if(saving)return;
  capture=-1;
  if(pid==0){Close();return;}
  Hide();
  if(channel!=null)channel.Write(0,512);
 }
 void SaveData(){
  try{
   // A volume-only save must not enable keyboard shortcuts.
   if(pid==0||!data.SequenceEqual(original)){
    string tmp=file+".tmp";
    File.WriteAllText(tmp,"["+string.Join(",",data)+"]");
    if(File.Exists(file))File.Replace(tmp,file,null);else File.Move(tmp,file);
   }
   if(pid==0||channel==null){Dismiss();return;}
   int requested=volume.Value;
   info.Text="Guardando volumen al "+requested+" %…";
   saving=true;
   Enabled=false;
   saveTimeout.Start();
   channel.Write(0,256+requested);
  }catch(Exception ex){saveTimeout.Stop();saving=false;Enabled=true;info.Text=ex.Message;}
 }
 void UpdateBadge(){
  IntPtr w=GetForegroundWindow();int id;GetWindowThreadProcessId(w,out id);
  Rectangle r;Point p=Point.Empty;
  if(!wheel||Visible||id!=pid||!GetClientRect(w,out r)||!ClientToScreen(w,ref p)||r.Height<300){badge.Hide();return;}
  double scale=Math.Min(r.Width/1920.0,r.Height/1080.0);
  int size=(int)(106*scale);
  badge.SetBounds(p.X+(r.Width-size)/2,p.Y+(int)((r.Height-1080*scale)/2+37*scale),size,size);
  if(!badge.Visible)badge.Show();
 }
 public PanelRadio(int owner){
  pid=owner;Text="VI Radio  ·  Apple Music";TopMost=true;FormBorderStyle=FormBorderStyle.FixedDialog;MaximizeBox=MinimizeBox=false;
  StartPosition=FormStartPosition.CenterScreen;Font=new Font("Segoe UI",10);BackColor=Color.FromArgb(25,25,33);ForeColor=Color.White;ClientSize=new Size(460,pid==0?464:520);
  TextAt("Apple Music    /    Controles",20,14,420).Font=new Font("Segoe UI",15,FontStyle.Bold);
  TextAt("Acción",20,55,130);TextAt("Tecla o ratón",165,55,125);TextAt("←  +  mando",301,55,145);
  for(int i=0;i<7;i++){
   int j=i,y=90+i*39;TextAt(labels[i],20,y,145);
   keys[i]=Btn("",164,y,121);keys[i].Click+=(s,e)=>{capture=j;RefreshKeys();info.Text="Pulsa una tecla o Ratón 4/5. Esc cancela.";};
   keys[i].MouseDown+=(s,e)=>{if(e.Button==MouseButtons.XButton1)Assign(5);if(e.Button==MouseButtons.XButton2)Assign(6);};
   if(i==0)continue;
   var cb=new ComboBox{DropDownStyle=ComboBoxStyle.DropDownList,Location=new Point(302,y+3),Width=137};
   cb.Items.AddRange(buttons);Controls.Add(cb);pads[i-1]=cb;
   cb.SelectionChangeCommitted+=(s,e)=>{int k=Array.IndexOf(data,cb.SelectedIndex,7);data[k]=data[j+6];data[j+6]=cb.SelectedIndex;RefreshKeys();};
  }
  int offset=pid==0?0:56;
  if(pid!=0){
   try{
    using(var map=System.IO.MemoryMappedFiles.MemoryMappedFile.OpenExisting("Local\\VIAppleVolume-"+pid))
     channel=map.CreateViewAccessor(0,4);
    Application.ThreadExit+=(s,e)=>channel.Dispose();
   }catch(IOException){}catch(UnauthorizedAccessException){}
   TextAt("Volumen",20,364,87);
   percent=TextAt("",374,364,70);
   percent.TextAlign=ContentAlignment.MiddleRight;
   percent.ForeColor=Color.LightPink;
   volume=new TrackBar{Minimum=0,Maximum=200,TickFrequency=20,LargeChange=10,
    Location=new Point(107,362),Width=270,AccessibleName="Volumen de la emisora"};
   volume.Enabled=channel!=null;
   volume.ValueChanged+=(s,e)=>{
    percent.Text=volume.Value+" %";
    if(!loadingVolume && channel!=null)channel.Write(0,1+volume.Value);
   };
   Controls.Add(volume);
  }
  info=TextAt("F5 también activa el modo a pie de VODKA.",20,363+offset,425);info.ForeColor=Color.LightPink;
  Btn("Restablecer",20,411+offset,125).Click+=(s,e)=>{data=(int[])defaults.Clone();if(volume!=null)volume.Value=100;capture=-1;RefreshKeys();};
  Btn("Cancelar",198,411+offset,110).Click+=(s,e)=>Dismiss();
  var save=Btn("Guardar",317,411+offset,122);save.BackColor=pink;save.Click+=(s,e)=>SaveData();
  LoadData();
  FormClosing+=(s,e)=>{if(pid!=0&&e.CloseReason==CloseReason.UserClosing){e.Cancel=true;Dismiss();}};
  if(pid==0)return;
  var timer=new System.Windows.Forms.Timer{Interval=50};timer.Tick+=(s,e)=>UpdateBadge();
  saveTimeout.Tick+=(s,e)=>{
   saveTimeout.Stop();saving=false;Enabled=true;
   info.Text="Sin confirmación del juego. Reintenta o cancela.";
  };
  Application.ThreadExit+=(s,e)=>{timer.Dispose();saveTimeout.Dispose();};
  var handle=Handle;
  new Thread(()=>{string line;while((line=Console.ReadLine())!=null){string a=line;BeginInvoke((Action)(()=>{
    if(a.StartsWith("menu ")){
     int level;
     if(!int.TryParse(a.Substring(5),out level)||level<0||level>200)level=100;
     loadingVolume=true;
     volume.Value=level;
     loadingVolume=false;
     percent.Text=level+" %";
     LoadData();info.Text=channel==null?"Volumen no disponible. Revisa la instalación.":"Volumen en vivo. Guardar confirma y Cancelar revierte.";badge.Hide();Show();Activate();
    }
    else if(a=="saved"||a=="save_error"){
     if(!saving)return;
     saveTimeout.Stop();saving=false;Enabled=true;
     if(a=="saved"){capture=-1;Hide();}
     else info.Text="No se pudo guardar apple_radio.toml. Reintenta.";
    }
    else {wheel=a=="show";timer.Enabled=wheel;UpdateBadge();}
   }));}BeginInvoke((Action)(()=>Application.ExitThread()));}){IsBackground=true}.Start();
 }
 [STAThread]static void Main(string[] args){
  SetProcessDPIAware();Application.EnableVisualStyles();
  int pid=args.Length==0?0:int.Parse(args[0]);var form=new PanelRadio(pid);
  if(pid==0)Application.Run(form);else Application.Run();
 }
}

