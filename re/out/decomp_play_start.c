=== FUN_1400d18f0 1400d18f0

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1400d18f0(longlong param_1,undefined4 param_2,undefined4 param_3)

{
  char cVar1;
  longlong *plVar2;
  undefined8 uVar3;
  longlong lVar4;
  undefined8 *puVar5;
  
  plVar2 = (longlong *)FUN_14010423c();
  if (plVar2 == (longlong *)0x0) {
    uVar3 = 0;
  }
  else {
    uVar3 = (**(code **)(*plVar2 + 0xe8))(plVar2);
  }
  lVar4 = FUN_1400e9a50(uVar3);
  if ((lVar4 != 0) && (*(char *)(lVar4 + 0x12d0) != '\0')) {
    FUN_140048b30(*(undefined8 *)(param_1 + 0x180),param_2);
    cVar1 = FUN_140044290(lVar4);
    if (cVar1 == '\0') {
      return;
    }
  }
  if (param_1 != DAT_140406850) {
    if (DAT_1404067e0 != 0) {
      BASS_StreamFree();
    }
    DAT_1404067e0 = 0;
    puVar5 = &DAT_140406858;
    if (7 < DAT_140406870) {
      puVar5 = DAT_140406858;
    }
    _DAT_140406868 = 0;
    *(undefined2 *)puVar5 = 0;
  }
  DAT_140406800 = 0;
  uRam0000000140406808 = 0;
  _DAT_1404067f0 = 0;
  _DAT_1404067f8 = 0;
  _DAT_140406810 = 0;
  _DAT_140406818 = 0;
  if (DAT_140406838 != DAT_140406840) {
    DAT_140406840 = DAT_140406838;
  }
  DAT_140406850 = param_1;
  FUN_14000a830(&DAT_1404067d8,param_2,param_3);
  return;
}


=== FUN_1400d1a40 1400d1a40

void FUN_1400d1a40(void)

{
  longlong *plVar1;
  undefined8 uVar2;
  
  uVar2 = 0;
  if (DAT_1404067e9 != '\0') {
    if (DAT_1404067e0 != 0) {
      BASS_ChannelStop();
    }
    if (DAT_140406850 != 0) {
      FUN_14000b6b0(&DAT_1404067d8,2);
    }
    timeKillEvent(DAT_140406878);
    DAT_140406878 = 0;
    DAT_1404067e9 = '\0';
  }
  plVar1 = (longlong *)FUN_14010423c();
  if (plVar1 != (longlong *)0x0) {
    uVar2 = (**(code **)(*plVar1 + 0xe8))(plVar1);
  }
  uVar2 = FUN_1400e9a50(uVar2);
  FUN_140044430(uVar2);
  return;
}


