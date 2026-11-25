=== FUN_14005a4e0 14005a4e0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14005a4e0(longlong param_1,longlong param_2)

{
  byte bVar1;
  int iVar2;
  undefined8 uVar3;
  undefined8 uVar4;
  undefined8 ***pppuVar5;
  undefined1 auStack_1d8 [32];
  undefined8 local_1b8;
  undefined1 local_1b0 [32];
  undefined1 local_190 [32];
  undefined4 local_170;
  ushort local_16c;
  ushort local_16a;
  undefined8 local_168;
  undefined8 local_160;
  undefined8 ***local_158 [2];
  ushort local_148;
  undefined6 uStack_146;
  ulonglong local_140;
  undefined8 local_138;
  undefined1 local_130 [16];
  undefined1 local_120 [8];
  undefined1 local_118 [224];
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_1d8;
  FUN_1402d2e00(&local_138,0,0x100);
  FUN_140031820(local_130);
  local_138 = 0x6174656d;
  uVar3 = FUN_1400034a0(local_1b0,*(longlong *)(param_1 + 8) + 0x10);
  local_16c = (ushort)(byte)local_16c;
  local_1b8 = uVar3;
  uVar4 = FUN_1400034a0(local_190,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x6c746974;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  local_138._4_4_ = local_138._4_4_ + 8;
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x30);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x74726f73;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x50);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x73747261;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x70);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x726e6567;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x90);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x6e677364;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  iVar2 = *(int *)(*(longlong *)(param_1 + 8) + 0xb0);
  if (iVar2 + 0x8000U < 0x10000) {
    local_16c = 1;
    local_170 = 0x66666964;
    local_16a = (ushort)iVar2;
    FUN_14005c240(local_120,&local_170,8);
    local_138._4_4_ = local_138._4_4_ + 8;
  }
  else {
    local_168 = 0x266666964;
    local_160 = CONCAT44(local_160._4_4_,iVar2);
    FUN_14005c240(local_120,&local_168,0xc);
    local_138._4_4_ = local_138._4_4_ + 0xc;
  }
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0xb8);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x6c766c70;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0xd8);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x74616577;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  local_160 = *(undefined8 *)(*(longlong *)(param_1 + 8) + 0xf8);
  local_168 = 0x374736e63;
  FUN_14005c240(local_120,&local_168,0x10);
  local_138._4_4_ = local_138._4_4_ + 0x10;
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x100);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x64696773;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x120);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x6e667677;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  local_160 = *(undefined8 *)(*(longlong *)(param_1 + 8) + 0x140);
  local_168 = 0x3666f7677;
  FUN_14005c240(local_120,&local_168,0x10);
  local_138._4_4_ = local_138._4_4_ + 0x10;
  local_160 = *(undefined8 *)(*(longlong *)(param_1 + 8) + 0x148);
  local_168 = 0x330707677;
  FUN_14005c240(local_120,&local_168,0x10);
  local_138._4_4_ = local_138._4_4_ + 0x10;
  local_160 = *(undefined8 *)(*(longlong *)(param_1 + 8) + 0x150);
  local_168 = 0x331707677;
  FUN_14005c240(local_120,&local_168,0x10);
  local_138._4_4_ = local_138._4_4_ + 0x10;
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x158);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x6b63616a;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x178);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x6e666762;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x198);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x63736762;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  bVar1 = *(byte *)(*(longlong *)(param_1 + 8) + 0x1b8);
  if (bVar1 < 0x8000) {
    local_16c = 1;
    local_170 = 0x79736762;
    local_16a = (ushort)bVar1;
    FUN_14005c240(local_120,&local_170,8);
    local_138._4_4_ = local_138._4_4_ + 8;
  }
  else {
    local_168 = 0x279736762;
    local_160 = CONCAT44(local_160._4_4_,(uint)bVar1);
    FUN_14005c240(local_120,&local_168,0xc);
    local_138._4_4_ = local_138._4_4_ + 0xc;
  }
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x1c0);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x6c636c66;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  iVar2 = *(int *)(*(longlong *)(param_1 + 8) + 0x1e0);
  if (iVar2 + 0x8000U < 0x10000) {
    local_16c = 1;
    local_170 = 0x78636c66;
    local_16a = (ushort)iVar2;
    FUN_14005c240(local_120,&local_170,8);
    local_138._4_4_ = local_138._4_4_ + 8;
  }
  else {
    local_168 = 0x278636c66;
    local_160 = CONCAT44(local_160._4_4_,iVar2);
    FUN_14005c240(local_120,&local_168,0xc);
    local_138._4_4_ = local_138._4_4_ + 0xc;
  }
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x1e8);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x67626c66;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x208);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x63736c66;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  iVar2 = *(int *)(*(longlong *)(param_1 + 8) + 0x228);
  if (iVar2 + 0x8000U < 0x10000) {
    local_16c = 1;
    local_170 = 0x6c69746d;
    local_16a = (ushort)iVar2;
    FUN_14005c240(local_120,&local_170,8);
    local_138._4_4_ = local_138._4_4_ + 8;
  }
  else {
    local_168 = 0x26c69746d;
    local_160 = CONCAT44(local_160._4_4_,iVar2);
    FUN_14005c240(local_120,&local_168,0xc);
    local_138._4_4_ = local_138._4_4_ + 0xc;
  }
  local_160 = *(undefined8 *)(*(longlong *)(param_1 + 8) + 0x230);
  local_168 = 0x36d70626d;
  FUN_14005c240(local_120,&local_168,0x10);
  local_138._4_4_ = local_138._4_4_ + 0x10;
  bVar1 = *(byte *)(*(longlong *)(param_1 + 8) + 0x238);
  if (bVar1 < 0x8000) {
    local_16c = 1;
    local_170 = 0x6c727474;
    local_16a = (ushort)bVar1;
    FUN_14005c240(local_120,&local_170,8);
    local_138._4_4_ = local_138._4_4_ + 8;
  }
  else {
    local_168 = 0x26c727474;
    local_160 = CONCAT44(local_160._4_4_,(uint)bVar1);
    FUN_14005c240(local_120,&local_168,0xc);
    local_138._4_4_ = local_138._4_4_ + 0xc;
  }
  bVar1 = *(byte *)(*(longlong *)(param_1 + 8) + 0x239);
  if (bVar1 < 0x8000) {
    local_16c = 1;
    local_170 = 0x73666f73;
    local_16a = (ushort)bVar1;
    FUN_14005c240(local_120,&local_170,8);
    local_138._4_4_ = local_138._4_4_ + 8;
  }
  else {
    local_168 = 0x273666f73;
    local_160 = CONCAT44(local_160._4_4_,(uint)bVar1);
    FUN_14005c240(local_120,&local_168,0xc);
    local_138._4_4_ = local_138._4_4_ + 0xc;
  }
  bVar1 = *(byte *)(*(longlong *)(param_1 + 8) + 0x23a);
  if (bVar1 < 0x8000) {
    local_16c = 1;
    local_170 = 0x6b6c6375;
    local_16a = (ushort)bVar1;
    FUN_14005c240(local_120,&local_170,8);
    local_138._4_4_ = local_138._4_4_ + 8;
  }
  else {
    local_168 = 0x26b6c6375;
    local_160 = CONCAT44(local_160._4_4_,(uint)bVar1);
    FUN_14005c240(local_120,&local_168,0xc);
    local_138._4_4_ = local_138._4_4_ + 0xc;
  }
  bVar1 = *(byte *)(*(longlong *)(param_1 + 8) + 0x23b);
  if (bVar1 < 0x8000) {
    local_16c = 1;
    local_170 = 0x676e6c78;
    local_16a = (ushort)bVar1;
    FUN_14005c240(local_120,&local_170,8);
    local_138._4_4_ = local_138._4_4_ + 8;
  }
  else {
    local_168 = 0x2676e6c78;
    local_160 = CONCAT44(local_160._4_4_,(uint)bVar1);
    FUN_14005c240(local_120,&local_168,0xc);
    local_138._4_4_ = local_138._4_4_ + 0xc;
  }
  bVar1 = *(byte *)(*(longlong *)(param_1 + 8) + 0x23c);
  if (bVar1 < 0x8000) {
    local_16c = 1;
    local_170 = 0x776d6762;
    local_16a = (ushort)bVar1;
    FUN_14005c240(local_120,&local_170,8);
    local_138._4_4_ = local_138._4_4_ + 8;
  }
  else {
    local_168 = 0x2776d6762;
    local_160 = CONCAT44(local_160._4_4_,(uint)bVar1);
    FUN_14005c240(local_120,&local_168,0xc);
    local_138._4_4_ = local_138._4_4_ + 0xc;
  }
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x240);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x736c7461;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x260);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x74737461;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x280);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x6c727564;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x2a0);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x7970636c;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x2c0);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x7079746c;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x2e0);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x6c72756c;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  iVar2 = *(int *)(*(longlong *)(param_1 + 8) + 4);
  if (iVar2 + 0x8000U < 0x10000) {
    local_16c = 1;
    local_170 = 0x72657678;
    local_16a = (ushort)iVar2;
    FUN_14005c240(local_120,&local_170,8);
    local_138._4_4_ = local_138._4_4_ + 8;
  }
  else {
    local_168 = 0x272657678;
    local_160 = CONCAT44(local_160._4_4_,iVar2);
    FUN_14005c240(local_120,&local_168,0xc);
    local_138._4_4_ = local_138._4_4_ + 0xc;
  }
  bVar1 = *(byte *)(*(longlong *)(param_1 + 8) + 0xc);
  if (bVar1 < 0x8000) {
    local_16c = 1;
    local_170 = 0x646c6678;
    local_16a = (ushort)bVar1;
    FUN_14005c240(local_120,&local_170,8);
    local_138._4_4_ = local_138._4_4_ + 8;
  }
  else {
    local_168 = 0x2646c6678;
    local_160 = CONCAT44(local_160._4_4_,(uint)bVar1);
    FUN_14005c240(local_120,&local_168,0xc);
    local_138._4_4_ = local_138._4_4_ + 0xc;
  }
  uVar3 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x300);
  local_16c = local_16c & 0xff;
  local_168 = uVar3;
  uVar4 = FUN_1400034a0(local_1b0,uVar3);
  FUN_1400038d0(local_158,uVar4);
  local_170 = 0x746d6d63;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  uVar4 = CONCAT62(uStack_146,local_148);
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,uVar4);
  local_138._4_4_ = local_138._4_4_ + (int)uVar4;
  FUN_140003430(local_158);
  FUN_140002a40(uVar3);
  iVar2 = *(int *)(*(longlong *)(param_1 + 8) + 0x410);
  if (iVar2 + 0x8000U < 0x10000) {
    local_16c = 1;
    local_170 = 0x4b435443;
    local_16a = (ushort)iVar2;
    FUN_14005c240(local_120,&local_170,8);
    local_138._4_4_ = local_138._4_4_ + 8;
  }
  else {
    local_168 = 0x24b435443;
    local_160 = CONCAT44(local_160._4_4_,iVar2);
    FUN_14005c240(local_120,&local_168,0xc);
    local_138._4_4_ = local_138._4_4_ + 0xc;
  }
  uVar4 = FUN_1400034a0(local_190,*(longlong *)(param_1 + 8) + 0x3f0);
  local_16c = local_16c & 0xff;
  local_168 = uVar4;
  uVar3 = FUN_1400034a0(local_1b0,uVar4);
  FUN_1400038d0(local_158,uVar3);
  local_170 = 0x4e46584c;
  local_16c = CONCAT11(local_16c._1_1_,4);
  local_16a = local_148;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  pppuVar5 = local_158;
  if (0xf < local_140) {
    pppuVar5 = local_158[0];
  }
  FUN_14005c240(local_120,pppuVar5,CONCAT62(uStack_146,local_148));
  local_138._4_4_ = local_138._4_4_ + (int)CONCAT62(uStack_146,local_148);
  FUN_140003430(local_158);
  FUN_140002a40(uVar4);
  local_168 = 0x34c435348;
  local_160 = DAT_1403986d0;
  FUN_14005c240(local_120,&local_168,0x10);
  local_138._4_4_ = local_138._4_4_ + 0x10;
  local_16c = 0;
  local_170 = 0;
  FUN_14005c240(local_120,&local_170,8);
  local_138._4_4_ = local_138._4_4_ + 8;
  FUN_14005c240(param_2 + 0x18,&local_138,8);
  *(int *)(param_2 + 4) = *(int *)(param_2 + 4) + 8;
  FUN_14005c3e0(param_2 + 0x18,local_118);
  *(int *)(param_2 + 4) = *(int *)(param_2 + 4) + local_138._4_4_;
  FUN_14002ff40(local_130);
  return;
}


