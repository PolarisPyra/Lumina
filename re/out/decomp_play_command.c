=== FUN_1400e1640 1400e1640

undefined8 FUN_1400e1640(longlong param_1,int param_2)

{
  int *piVar1;
  int iVar2;
  longlong lVar3;
  undefined8 *puVar4;
  longlong *plVar5;
  longlong lVar6;
  undefined8 uVar7;
  undefined4 uVar8;
  float fVar9;
  undefined8 extraout_XMM0_Qa;
  longlong local_res18;
  longlong local_res20;
  
  if (((param_2 == 0x8007) || (param_2 == 0x80fc)) && (DAT_1404067e9 != '\0')) {
    FUN_1400d1a40();
    FUN_14000b6b0(&DAT_1404067d8,6);
  }
  else {
    lVar3 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x48);
    lVar6 = 0;
    if (*(int *)(lVar3 + -0x10) == 0) {
      puVar4 = (undefined8 *)FUN_1400c0ae0(lVar3,&local_res20,0x20e);
      uVar7 = *puVar4;
      puVar4 = (undefined8 *)FUN_1400c0ae0(extraout_XMM0_Qa,&local_res18,0x20d);
      FUN_1400c0360(&DAT_140406500,*puVar4,uVar7,0,0,1,0,L"{2C5E29DA-E20F-4E21-AC44-61FC29AEFB6A}");
      LOCK();
      piVar1 = (int *)(local_res18 + -8);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 < 2) {
        (**(code **)(**(longlong **)(local_res18 + -0x18) + 8))();
      }
      LOCK();
      piVar1 = (int *)(local_res20 + -8);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 < 2) {
        (**(code **)(**(longlong **)(local_res20 + -0x18) + 8))();
      }
    }
    if (param_2 == 0x803f) {
      FUN_1400d1a40();
      uVar7 = *(undefined8 *)(param_1 + 0xe8);
      uVar8 = 0;
      fVar9 = DAT_140398620;
    }
    else {
      uVar7 = *(undefined8 *)(param_1 + 0xe8);
      if (param_2 == 0x80fc) {
        fVar9 = (float)DAT_1404066e0 / DAT_1403987cc;
      }
      else {
        fVar9 = DAT_140398620;
      }
      uVar8 = *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28);
    }
    FUN_1400d18f0(uVar7,uVar8,fVar9);
    plVar5 = (longlong *)FUN_14010423c();
    if (plVar5 != (longlong *)0x0) {
      lVar6 = (**(code **)(*plVar5 + 0xe8))(plVar5);
    }
    (**(code **)(*(longlong *)(lVar6 + 0x7450) + 0x740))();
  }
  return 1;
}


